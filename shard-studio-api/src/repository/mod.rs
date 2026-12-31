pub mod delete;
pub mod read;
pub mod write;

use crate::{
    error::{AppError, AppResult},
    model::report_model::KeyFrequency,
};
use delete::BulkDelete;
use error_stack::{IntoReport, ResultExt, bail};
use read::BulkRead;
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
            "CREATE UNLOGGED TABLE IF NOT EXISTS data_objects (\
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

        sqlx::query("CREATE INDEX IF NOT EXISTS data_objects_id_idx ON data_objects (id)")
            .execute(&self.pool)
            .await
            .change_context(AppError::DatabaseError(
                "failed to create data_objects id index".into(),
            ))?;

        Ok(())
    }

    /// Writes the data cached by the operating system to the disk.
    pub async fn flush_to_disk(&self) -> AppResult<()> {
        sqlx::query("COPY (SELECT WHERE false) TO PROGRAM 'sync'")
            .execute(&self.pool)
            .await
            .change_context(AppError::DatabaseError(
                "failed to flush the database to the disk".into(),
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

    /// Starts a bulk read.
    pub async fn bulk_read(&self) -> AppResult<BulkRead> {
        BulkRead::begin(&self.pool).await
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
