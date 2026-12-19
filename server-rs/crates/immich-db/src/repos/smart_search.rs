use std::sync::atomic::{AtomicU32, Ordering};

use immich_core::enums::{DatabaseExtension, VectorIndex};
use sqlx::{AssertSqlSafe, PgExecutor, PgPool};
use uuid::Uuid;

const LOG_TARGET: &str = "DatabaseRepository";
const DEFAULT_DIM_SIZE: i32 = 512;
pub const VECTORCHORD_LIST_SLACK_FACTOR: f64 = 1.2;

static CLIP_PROBES: AtomicU32 = AtomicU32::new(1);
static FACE_PROBES: AtomicU32 = AtomicU32::new(1);

fn probe_cell(index: VectorIndex) -> &'static AtomicU32 {
    match index {
        VectorIndex::Clip => &CLIP_PROBES,
        VectorIndex::Face => &FACE_PROBES,
    }
}

pub fn probes(index: VectorIndex) -> u32 {
    probe_cell(index).load(Ordering::Relaxed)
}

pub fn set_probes(index: VectorIndex, value: u32) {
    probe_cell(index).store(value, Ordering::Relaxed);
}

pub fn vector_index_query(
    extension: DatabaseExtension,
    table: &str,
    index: VectorIndex,
    lists: i64,
) -> Option<String> {
    match extension {
        DatabaseExtension::VectorChord => Some(format!(
            "\n        CREATE INDEX IF NOT EXISTS {index} ON {table} USING vchordrq (embedding halfvec_cosine_ops) WITH (options = $$\n        rerank_in_table = true\n        residual_quantization = {}\n        [build.internal]\n        lists = [{lists}]\n        spherical_centroids = true\n        build_threads = 4\n        sampling_factor = 1024\n        $$)",
            index == VectorIndex::Clip
        )),
        DatabaseExtension::Vector => Some(format!(
            "\n        CREATE INDEX IF NOT EXISTS {index} ON {table}\n        USING hnsw (embedding halfvec_cosine_ops)\n        WITH (ef_construction = 300, m = 16)"
        )),
        _ => None,
    }
}

fn unsupported(extension: DatabaseExtension) -> sqlx::Error {
    sqlx::Error::Protocol(format!("Unsupported vector extension: '{extension}'"))
}

fn clz32(value: f64) -> u32 {
    let truncated = if value.is_finite() {
        value.trunc()
    } else {
        0.0
    };
    let wrapped = truncated.rem_euclid(4_294_967_296.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let bits = wrapped as u32;
    bits.leading_zeros()
}

fn js_shift(shift: u32) -> i64 {
    i64::from(1_i32.wrapping_shl(shift))
}

pub fn target_list_count(count: f64) -> i64 {
    if count < 128_000.0 {
        return 1;
    }
    if count < 2_048_000.0 {
        js_shift(32 - clz32(count / 1000.0))
    } else {
        js_shift(33 - clz32(count.sqrt()))
    }
}

pub fn target_probe_count(lists: i64) -> u32 {
    u32::try_from(lists.div_euclid(8) + i64::from(lists.rem_euclid(8) != 0)).unwrap_or(1)
}

pub fn parse_lists(indexdef: &str) -> i64 {
    indexdef
        .find("lists = [")
        .map(|start| &indexdef[start + "lists = [".len()..])
        .and_then(|rest| {
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .unwrap_or(1)
}

pub async fn get_dimension_size(
    executor: impl PgExecutor<'_>,
    table: &str,
    column: &str,
) -> Result<i32, sqlx::Error> {
    let dim_size: Option<i32> = sqlx::query_scalar(
        "SELECT atttypmod as dimsize
      FROM pg_attribute f
        JOIN pg_class c ON c.oid = f.attrelid
      WHERE c.relkind = 'r'::char
        AND f.attnum > 0
        AND c.relname = $1::text
        AND f.attname = $2::text",
    )
    .bind(table)
    .bind(column)
    .fetch_optional(executor)
    .await?;
    match dim_size {
        Some(size) if (1..=65_536).contains(&size) => Ok(size),
        _ => {
            tracing::warn!(target: LOG_TARGET, "Could not retrieve dimension size of column '{column}' in table '{table}', assuming {DEFAULT_DIM_SIZE}");
            Ok(DEFAULT_DIM_SIZE)
        }
    }
}

pub async fn get_row_count(executor: impl PgExecutor<'_>, table: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "select count(*) as \"count\" from \"{table}\" as \"t\""
    )))
    .fetch_one(executor)
    .await
}

pub async fn vacuum(pool: &PgPool, analyze: bool, table: Option<&str>) {
    let statement = format!(
        "VACUUM {} {}",
        if analyze { "ANALYZE" } else { "" },
        table.unwrap_or_default()
    );
    let name = table.unwrap_or("database");
    match sqlx::raw_sql(AssertSqlSafe(statement)).execute(pool).await {
        Ok(_) => {
            tracing::info!(target: LOG_TARGET, "Vacuumed {name} with analyze={analyze}");
        }
        Err(error) => {
            tracing::warn!(target: LOG_TARGET, "Failed to vacuum {name}: {error}");
            tracing::warn!(target: LOG_TARGET, "If using Docker, consider increasing shm_size for the database.");
        }
    }
}

pub async fn reindex_vectors(
    pool: &PgPool,
    extension: DatabaseExtension,
    index: VectorIndex,
    lists: Option<i64>,
) -> Result<(), sqlx::Error> {
    tracing::info!(target: LOG_TARGET, "Reindexing {index} (This may take a while, do not restart)");
    let table = index.table();
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name as \"columnName\" FROM information_schema.columns WHERE table_name = $1",
    )
    .bind(table)
    .fetch_all(pool)
    .await?;
    if columns.is_empty() {
        tracing::warn!(target: LOG_TARGET, "Table {table} does not exist, skipping reindexing. This is only normal if this is a new Immich instance.");
        return Ok(());
    }
    sqlx::raw_sql(AssertSqlSafe(format!(
        "ALTER TABLE {table} SET (toast_tuple_target = 8160)"
    )))
    .execute(pool)
    .await?;
    let dim_size = get_dimension_size(pool, table, "embedding").await?;
    let lists = match lists.filter(|lists| *lists != 0) {
        Some(lists) => lists,
        None => {
            let count = get_row_count(pool, table).await?;
            #[allow(clippy::cast_precision_loss)]
            target_list_count(count as f64)
        }
    };
    let create =
        vector_index_query(extension, table, index, lists).ok_or_else(|| unsupported(extension))?;

    let mut tx = pool.begin().await?;
    sqlx::raw_sql(AssertSqlSafe(format!("DROP INDEX IF EXISTS {index}")))
        .execute(&mut *tx)
        .await?;
    if table == "smart_search" {
        sqlx::raw_sql(AssertSqlSafe(format!(
            "ALTER TABLE {table} DROP CONSTRAINT IF EXISTS dim_size_constraint"
        )))
        .execute(&mut *tx)
        .await?;
    }
    if columns.iter().all(|column| column != "embedding") {
        tracing::warn!(target: LOG_TARGET, "Column 'embedding' does not exist in table '{table}', truncating and adding column.");
        sqlx::raw_sql(AssertSqlSafe(format!("TRUNCATE TABLE {table}")))
            .execute(&mut *tx)
            .await?;
        sqlx::raw_sql(AssertSqlSafe(format!(
            "ALTER TABLE {table} ADD COLUMN embedding real[] NOT NULL"
        )))
        .execute(&mut *tx)
        .await?;
    }
    sqlx::raw_sql(AssertSqlSafe(format!(
        "ALTER TABLE {table} ALTER COLUMN embedding SET DATA TYPE real[]"
    )))
    .execute(&mut *tx)
    .await?;
    sqlx::raw_sql(AssertSqlSafe(format!(
        "\n        ALTER TABLE {table}\n        ALTER COLUMN embedding\n        SET DATA TYPE halfvec({dim_size})\n      "
    )))
    .execute(&mut *tx)
    .await?;
    sqlx::raw_sql(AssertSqlSafe(create))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    tracing::info!(target: LOG_TARGET, "Reindexed {index}");

    let pool = pool.clone();
    tokio::spawn(async move {
        vacuum(&pool, false, Some(table)).await;
    });
    Ok(())
}

pub async fn set_dimension_size(
    pool: &PgPool,
    extension: DatabaseExtension,
    dim_size: i32,
) -> Result<(), sqlx::Error> {
    let create = vector_index_query(extension, "smart_search", VectorIndex::Clip, 1)
        .ok_or_else(|| unsupported(extension))?;

    let mut tx = pool.begin().await?;
    sqlx::query(r#"delete from "smart_search""#)
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"alter table "smart_search" drop constraint if exists "dim_size_constraint""#)
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(AssertSqlSafe(format!(
        r#"alter table "smart_search" add constraint dim_size_constraint check (array_length(embedding::real[], 1) = {dim_size})"#
    )))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    let mut tx = pool.begin().await?;
    sqlx::query("drop index if exists clip_index")
        .execute(&mut *tx)
        .await?;
    sqlx::raw_sql(AssertSqlSafe(format!(
        r#"alter table "smart_search" alter column "embedding" type halfvec({dim_size})"#
    )))
    .execute(&mut *tx)
    .await?;
    sqlx::raw_sql(AssertSqlSafe(create))
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"alter table "smart_search" drop constraint if exists "dim_size_constraint""#)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    set_probes(VectorIndex::Clip, 1);

    vacuum(pool, true, Some("smart_search")).await;
    Ok(())
}

pub async fn delete_all_search_embeddings(
    executor: impl PgExecutor<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"truncate "smart_search""#)
        .execute(executor)
        .await?;
    Ok(())
}

pub async fn upsert(
    executor: impl PgExecutor<'_>,
    asset_id: Uuid,
    embedding: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"insert into "smart_search" ("assetId", "embedding") values ($1, $2::halfvec) on conflict ("assetId") do update set "embedding" = "excluded"."embedding""#,
    )
    .bind(asset_id)
    .bind(embedding)
    .execute(executor)
    .await?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct ClipEncodingAsset {
    pub id: Uuid,
    pub visibility: String,
    #[sqlx(rename = "previewPath")]
    pub preview_path: Option<String>,
}

pub async fn get_for_clip_encoding(
    executor: impl PgExecutor<'_>,
    id: Uuid,
) -> Result<Option<ClipEncodingAsset>, sqlx::Error> {
    sqlx::query_as(
        r#"select
  "asset"."id",
  "asset"."visibility"::text as "visibility",
  coalesce(
    (
      select "asset_file"."path"
      from "asset_file"
      where "asset_file"."assetId" = "asset"."id"
        and "asset_file"."type" = 'preview'
        and "asset_file"."isEdited" = true
      limit 1
    ),
    (
      select "asset_file"."path"
      from "asset_file"
      where "asset_file"."assetId" = "asset"."id"
        and "asset_file"."type" = 'preview'
      limit 1
    )
  ) as "previewPath"
from
  "asset"
where
  "asset"."id" = $1"#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

pub async fn stream_for_encode_clip(
    executor: impl PgExecutor<'_>,
    force: bool,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let filter = if force {
        ""
    } else {
        r#"
  and not exists (
    select
    from
      "smart_search"
    where
      "assetId" = "asset"."id"
  )"#
    };
    sqlx::query_scalar(AssertSqlSafe(format!(
        r#"select
  "asset"."id"
from
  "asset"
  inner join "asset_job_status" as "job_status" on "assetId" = "asset"."id"
where
  "asset"."visibility" != 'hidden'
  and "asset"."deletedAt" is null
  and exists (
    select
    from
      "asset_file"
    where
      "assetId" = "asset"."id"
      and "asset_file"."type" = 'preview'
  ){filter}"#
    )))
    .fetch_all(executor)
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_counts_match_node() {
        assert_eq!(target_list_count(0.0), 1);
        assert_eq!(target_list_count(127_999.0), 1);
        assert_eq!(target_list_count(128_000.0), 256);
        assert_eq!(target_list_count(255_999.0), 256);
        assert_eq!(target_list_count(256_000.0), 512);
        assert_eq!(target_list_count(1_000_000.0), 1024);
        assert_eq!(target_list_count(2_047_999.0), 2048);
        assert_eq!(target_list_count(2_048_000.0), 4096);
        assert_eq!(target_list_count(10_000_000.0), 8192);
        assert_eq!(
            target_list_count(128_000.0 * VECTORCHORD_LIST_SLACK_FACTOR),
            256
        );
        assert_eq!(target_probe_count(1), 1);
        assert_eq!(target_probe_count(8), 1);
        assert_eq!(target_probe_count(9), 2);
        assert_eq!(target_probe_count(256), 32);
    }

    #[test]
    fn parses_lists_from_indexdef() {
        assert_eq!(
            parse_lists(
                "CREATE INDEX clip_index ON public.smart_search USING vchordrq (embedding halfvec_cosine_ops) WITH (options='\n        [build.internal]\n        lists = [256]\n')"
            ),
            256
        );
        assert_eq!(parse_lists("CREATE INDEX x USING hnsw"), 1);
        assert_eq!(parse_lists("lists = []"), 1);
    }

    #[test]
    fn index_query_matches_node() {
        assert_eq!(
            vector_index_query(
                DatabaseExtension::VectorChord,
                "smart_search",
                VectorIndex::Clip,
                1
            )
            .as_deref(),
            Some(
                "\n        CREATE INDEX IF NOT EXISTS clip_index ON smart_search USING vchordrq (embedding halfvec_cosine_ops) WITH (options = $$\n        rerank_in_table = true\n        residual_quantization = true\n        [build.internal]\n        lists = [1]\n        spherical_centroids = true\n        build_threads = 4\n        sampling_factor = 1024\n        $$)"
            )
        );
        assert!(
            vector_index_query(
                DatabaseExtension::VectorChord,
                "face_search",
                VectorIndex::Face,
                4
            )
            .is_some_and(
                |sql| sql.contains("residual_quantization = false") && sql.contains("lists = [4]")
            )
        );
        assert!(
            vector_index_query(
                DatabaseExtension::Vector,
                "face_search",
                VectorIndex::Face,
                4
            )
            .is_some_and(|sql| sql.contains("USING hnsw"))
        );
        assert!(vector_index_query(DatabaseExtension::Cube, "t", VectorIndex::Face, 1).is_none());
    }
}
