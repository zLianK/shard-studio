use crate::{
    error::{AppError, AppResult},
    generator::DataObject,
};
use bytes::Bytes;
use error_stack::{ResultExt, bail};
use futures_util::{StreamExt, stream::BoxStream};
use sqlx::{PgPool, postgres::PgPoolCopyExt};

/// Statement that opens the stream of a bulk read.
const COPY_OUT_STATEMENT: &str = "COPY data_objects (row_id, id, text) TO STDOUT";

/// A row read from the database.
pub type Row = (i64, DataObject);

/// A bulk read of the database, consumed in batches.
pub struct BulkRead {
    chunks: BoxStream<'static, sqlx::Result<Bytes>>,
    pending: Vec<u8>,
}

impl BulkRead {
    /// Starts a bulk read. The rows are streamed from the database with
    /// a single copy, which sees them as they were when it started.
    pub async fn begin(pool: &PgPool) -> AppResult<Self> {
        let chunks = pool
            .copy_out_raw(COPY_OUT_STATEMENT)
            .await
            .change_context(AppError::DatabaseError("failed to begin bulk read".into()))?;
        let pending = Vec::new();
        Ok(Self { chunks, pending })
    }

    /// Returns the next rows, at least `limit` of them unless the read is
    /// ending. An empty batch means every row was read.
    pub async fn next_batch(&mut self, limit: usize) -> AppResult<Vec<Row>> {
        let mut batch = Vec::with_capacity(limit);
        while batch.len() < limit {
            let Some(chunk) = self.chunks.next().await else {
                if !self.pending.is_empty() {
                    bail!(AppError::DatabaseError(
                        "bulk read ended in the middle of a row".into()
                    ));
                }
                break;
            };
            let chunk = chunk.change_context(AppError::DatabaseError(
                "failed to read data objects from the database".into(),
            ))?;
            self.pending.extend_from_slice(&chunk);
            parse_rows(&mut self.pending, &mut batch)?;
        }
        Ok(batch)
    }
}

/// Moves every complete line of `pending` into `rows`.
fn parse_rows(pending: &mut Vec<u8>, rows: &mut Vec<Row>) -> AppResult<()> {
    let Some(last_newline) = pending.iter().rposition(is_newline) else {
        return Ok(());
    };
    for line in pending[..last_newline].split(is_newline) {
        let Some(row) = parse_row(line) else {
            bail!(AppError::DatabaseError(
                "failed to parse a data object".into()
            ));
        };
        rows.push(row);
    }
    pending.drain(..=last_newline);
    Ok(())
}

/// Returns true if the byte is a newline.
fn is_newline(byte: &u8) -> bool {
    *byte == b'\n'
}

/// Parses a line of the COPY text format.
fn parse_row(line: &[u8]) -> Option<Row> {
    let mut columns = std::str::from_utf8(line).ok()?.split('\t');
    let row_id = columns.next()?.parse().ok()?;
    let id = columns.next()?.parse().ok()?;
    let text = columns.next()?.to_string();
    Some((row_id, DataObject { id, text }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the values of each row, to compare them in the assertions.
    fn values(rows: &[Row]) -> Vec<(i64, u64, &str)> {
        rows.iter()
            .map(|(row_id, object)| (*row_id, object.id, object.text.as_str()))
            .collect()
    }

    #[test]
    fn complete_rows_are_parsed() {
        let mut pending = b"1\t7\tabc\n2\t8\tdef\n".to_vec();
        let mut rows = Vec::new();
        parse_rows(&mut pending, &mut rows).unwrap();
        assert_eq!(values(&rows), [(1, 7, "abc"), (2, 8, "def")]);
        assert!(pending.is_empty());
    }

    #[test]
    fn incomplete_row_stays_pending() {
        let mut pending = b"1\t7\tabc\n2\t8\td".to_vec();
        let mut rows = Vec::new();
        parse_rows(&mut pending, &mut rows).unwrap();
        assert_eq!(values(&rows), [(1, 7, "abc")]);
        assert_eq!(pending, b"2\t8\td");
    }

    #[test]
    fn row_split_across_chunks_is_parsed_once_complete() {
        let mut pending = b"2\t8\td".to_vec();
        let mut rows = Vec::new();
        parse_rows(&mut pending, &mut rows).unwrap();
        assert!(rows.is_empty());

        pending.extend_from_slice(b"ef\n");
        parse_rows(&mut pending, &mut rows).unwrap();
        assert_eq!(values(&rows), [(2, 8, "def")]);
        assert!(pending.is_empty());
    }

    #[test]
    fn malformed_row_is_rejected() {
        let mut pending = b"1\tseven\tabc\n".to_vec();
        assert!(parse_rows(&mut pending, &mut Vec::new()).is_err());
    }
}
