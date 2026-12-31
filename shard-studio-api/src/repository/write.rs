use crate::{
    error::{AppError, AppResult},
    generator::DataObject,
};
use error_stack::ResultExt;
use sqlx::{
    PgPool, Postgres,
    pool::PoolConnection,
    postgres::{PgCopyIn, PgPoolCopyExt},
};

/// Statement that opens the stream of a bulk write.
const COPY_STATEMENT: &str = "COPY data_objects (id, text) FROM STDIN";

/// Number of bytes buffered by a bulk write before they are sent to the database.
const FLUSH_BYTES: usize = 256 * 1024;

/// A bulk write into the database. Dropping it without
/// calling commit discards everything added through it.
pub struct BulkWrite {
    copy: PgCopyIn<PoolConnection<Postgres>>,
    buffer: Vec<u8>,
}

impl BulkWrite {
    /// Starts a bulk write. The data objects are streamed to the database with
    /// a single copy, which is committed only once, at the end.
    pub async fn begin(pool: &PgPool) -> AppResult<Self> {
        let copy = pool
            .copy_in_raw(COPY_STATEMENT)
            .await
            .change_context(AppError::DatabaseError("failed to begin bulk write".into()))?;
        let buffer = Vec::new();
        Ok(Self { copy, buffer })
    }

    /// Adds a data object, sending the buffered ones once there are enough.
    /// Returns the number of bytes of its row.
    pub async fn add(&mut self, object: DataObject) -> AppResult<u64> {
        let row = object.into_row();
        self.buffer.extend_from_slice(&row);
        if self.buffer.len() >= FLUSH_BYTES {
            self.flush().await?;
        }
        Ok(row.len() as u64)
    }

    /// Sends the buffered data objects and commits the write.
    pub async fn commit(mut self) -> AppResult<()> {
        self.flush().await?;
        self.copy
            .finish()
            .await
            .change_context(AppError::DatabaseError(
                "failed to commit bulk write".into(),
            ))?;
        Ok(())
    }

    /// Flushes the buffered data objects to the database.
    async fn flush(&mut self) -> AppResult<()> {
        self.copy
            .send(self.buffer.as_slice())
            .await
            .change_context(AppError::DatabaseError(
                "failed to send data objects to the database".into(),
            ))?;
        self.buffer.clear();
        Ok(())
    }
}
