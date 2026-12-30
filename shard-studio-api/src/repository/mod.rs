pub mod delete;
pub mod write;

use crate::{
    error::{AppError, AppResult},
    generator::DataObject,
    model::report_model::KeyFrequency,
};
use delete::BulkDelete;
use error_stack::{IntoReport, ResultExt, bail};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::time::Duration;
use tokio::time::sleep;
use write::BulkWrite;

/// Statement to compute the size of the rows in bytes.
const DATA_BYTES_QUERY: &str = "SELECT COALESCE(SUM(octet_length(id::text) + octet_length(text) + 2), 0)::BIGINT FROM data_objects";

/// PostgreSQL Repository.
#[derive(Debug, Clone)]
pub struct PostgresRepository {
    pool: PgPool,
}

impl PostgresRepository {
    /// Connects to the PostgreSQL instance exposed on the given host port.
    pub async fn connect(host_port: u16) -> AppResult<Self> {
        let url = format!("postgres://username:password@localhost:{host_port}/postgres");

        let mut attempts_left = 50;
        loop {
            match PgPoolOptions::new().max_connections(5).connect(&url).await {
                Ok(pool) => return Ok(Self { pool }),
                Err(_) if attempts_left > 1 => {
                    attempts_left -= 1;
                    sleep(Duration::from_millis(100)).await;
                }
                Err(err) => {
                    bail!(err.into_report().change_context(AppError::DatabaseError(
                        "failed to connect to postgres".into()
                    )));
                }
            }
        }
    }

    /// Closes the connection pool.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    /// Creates the table used to store generated data objects.
    pub async fn create_table(&self) -> AppResult<()> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS data_objects (\
                row_id BIGSERIAL PRIMARY KEY, \
                id BIGINT NOT NULL, \
                text CHAR(200) NOT NULL\
            )",
        )
        .execute(&self.pool)
        .await
        .change_context(AppError::DatabaseError(
            "failed to create data_objects table".into(),
        ))?;

        Ok(())
    }

    /// Returns the frequency histogram of the keys, ordered by key.
    pub async fn key_histogram(&self) -> AppResult<Vec<KeyFrequency>> {
        let rows: Vec<(i64, i64)> =
            sqlx::query_as("SELECT id, COUNT(*) FROM data_objects GROUP BY id ORDER BY id")
                .fetch_all(&self.pool)
                .await
                .change_context(AppError::DatabaseError(
                    "failed to compute key histogram".into(),
                ))?;

        Ok(rows
            .into_iter()
            .map(|(key, count)| KeyFrequency { key, count })
            .collect())
    }

    /// Returns the size of the stored rows.
    pub async fn data_bytes(&self) -> AppResult<u64> {
        let bytes: i64 = sqlx::query_scalar(DATA_BYTES_QUERY)
            .fetch_one(&self.pool)
            .await
            .change_context(AppError::DatabaseError(
                "failed to compute data size".into(),
            ))?;

        Ok(bytes as u64)
    }

    /// Returns up to `limit` rows after `after_row_id`.
    pub async fn fetch_batch(
        &self,
        after_row_id: i64,
        limit: i64,
    ) -> AppResult<Vec<(i64, DataObject)>> {
        let rows: Vec<(i64, i64, String)> = sqlx::query_as(
            "SELECT row_id, id, text FROM data_objects WHERE row_id > $1 ORDER BY row_id LIMIT $2",
        )
        .bind(after_row_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .change_context(AppError::DatabaseError(
            "failed to fetch data objects batch".into(),
        ))?;

        Ok(rows
            .into_iter()
            .map(|(row_id, id, text)| {
                (
                    row_id,
                    DataObject {
                        id: id as u64,
                        text,
                    },
                )
            })
            .collect())
    }

    /// Starts a bulk delete.
    pub async fn bulk_delete(&self) -> AppResult<BulkDelete> {
        BulkDelete::begin(&self.pool).await
    }

    /// Starts a bulk write.
    pub async fn bulk_write(&self) -> AppResult<BulkWrite> {
        BulkWrite::begin(&self.pool).await
    }
}
