use serde_json::Value;
use sqlx::Row;

use crate::Orchestrator;
use crate::backends::Backend;
use crate::error::{FutoError, FutoResult};

#[derive(Clone)]
pub struct BackendRow {
    pub id: String,
    pub configuration: Value,
    pub backend: Option<Backend>,
}

fn row_to_backend(
    orchestrator: &Orchestrator,
    row: &sqlx::postgres::PgRow,
) -> FutoResult<BackendRow> {
    let id: String = row.try_get("id")?;
    let configuration: Value = row.try_get("configuration")?;
    let backend = Backend::create(orchestrator, &configuration);
    Ok(BackendRow {
        id,
        configuration,
        backend,
    })
}

impl BackendRow {
    pub fn backend(&self) -> FutoResult<&Backend> {
        self.backend
            .as_ref()
            .ok_or_else(|| FutoError::type_error("Cannot read properties of undefined"))
    }
}

impl Orchestrator {
    pub async fn backend_repo_update(
        &self,
        id: &str,
        configuration: &Value,
    ) -> FutoResult<BackendRow> {
        let row = sqlx::query(
            r#"INSERT INTO futo_backups_backends ("id", "configuration") VALUES ($1::uuid, $2)
               ON CONFLICT ("id") DO UPDATE SET "configuration" = $2
               RETURNING "id"::text, "configuration""#,
        )
        .bind(id)
        .bind(configuration)
        .fetch_one(&self.db)
        .await?;
        row_to_backend(self, &row)
    }

    pub async fn backend_repo_create(&self, configuration: &Value) -> FutoResult<BackendRow> {
        let row = sqlx::query(
            r#"INSERT INTO futo_backups_backends ("configuration") VALUES ($1)
               RETURNING "id"::text, "configuration""#,
        )
        .bind(configuration)
        .fetch_one(&self.db)
        .await?;
        row_to_backend(self, &row)
    }

    pub async fn backend_repo_get_all(&self) -> FutoResult<Vec<BackendRow>> {
        let rows = sqlx::query(r#"SELECT "id"::text, "configuration" FROM futo_backups_backends"#)
            .fetch_all(&self.db)
            .await?;
        rows.iter().map(|row| row_to_backend(self, row)).collect()
    }

    pub async fn backend_repo_get(&self, id: &str) -> FutoResult<Option<BackendRow>> {
        if id.is_empty() {
            return Ok(None);
        }
        let row = sqlx::query(r#"SELECT "id"::text, "configuration" FROM futo_backups_backends WHERE "id" = $1::uuid"#)
            .bind(id)
            .fetch_optional(&self.db)
            .await?;
        row.map(|row| row_to_backend(self, &row)).transpose()
    }

    pub async fn backend_repo_delete(&self, id: &str) -> FutoResult<()> {
        sqlx::query(r#"DELETE FROM futo_backups_backends WHERE "id" = $1::uuid"#)
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
