use crate::error::{AppError, AppResult};
use error_stack::ResultExt;
use sqlx::{PgPool, Postgres, Transaction};

/// A delete in batches.
pub struct BulkDelete {
    transaction: Transaction<'static, Postgres>,
}

impl BulkDelete {
    /// Starts a delete in batches. Every batch runs within a single
    /// transaction, committed only once, at the end.
    pub async fn begin(pool: &PgPool) -> AppResult<Self> {
        let transaction = pool.begin().await.change_context(AppError::DatabaseError(
            "failed to begin bulk delete".into(),
        ))?;

        Ok(Self { transaction })
    }

    /// Deletes the rows with the given ids.
    pub async fn add(&mut self, row_ids: &[i64]) -> AppResult<()> {
        sqlx::query("DELETE FROM data_objects WHERE row_id = ANY($1)")
            .bind(row_ids)
            .execute(&mut *self.transaction)
            .await
            .change_context(AppError::DatabaseError(
                "failed to delete data objects".into(),
            ))?;

        Ok(())
    }

    /// Commits the deleted batches.
    pub async fn commit(self) -> AppResult<()> {
        self.transaction
            .commit()
            .await
            .change_context(AppError::DatabaseError(
                "failed to commit bulk delete".into(),
            ))
    }
}
