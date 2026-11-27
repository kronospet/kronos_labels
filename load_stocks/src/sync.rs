use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use sqlx::SqlitePool;

use crate::database::{self, UpsertOutcome};

const ORACLE_FETCH_BATCH_SIZE: u32 = 1_000;

const STOCKS_SQL: &str = r#"
SELECT
    lce_codigo,
    lce_descri
FROM f_locest
ORDER BY lce_codigo
"#;

struct StocksPayload {
    headers_csv: String,
    rows_csv: String,
    row_count: usize,
    col_count: usize,
}

#[derive(Debug, Clone)]
pub struct SyncStats {
    pub outcome: UpsertOutcome,
    pub row_count: usize,
    pub col_count: usize,
    pub elapsed: Duration,
}

/// Busca todos os locais de estoque no Oracle em uma thread de bloqueio e atualiza
/// o dataset alvo no banco SQLite (`kronos_labels.db`).
pub async fn sync_stocks(sqlite_pool: &SqlitePool, dataset_name: &str) -> Result<SyncStats> {
    let started = Instant::now();

    let payload = tokio::task::spawn_blocking(fetch_stocks_csv)
        .await
        .context("[ERR_SYNC] Oracle fetch task panicked")??;

    let outcome = database::upsert_dataset(
        sqlite_pool,
        dataset_name,
        &payload.headers_csv,
        &payload.rows_csv,
    )
    .await?;

    Ok(SyncStats {
        outcome,
        row_count: payload.row_count,
        col_count: payload.col_count,
        elapsed: started.elapsed(),
    })
}

/// Executa a consulta no Oracle e serializa `headers` e `rows` no mesmo formato CSV
/// usado por `kronos_labels` (`src/core/db/mod.rs`).
fn fetch_stocks_csv() -> Result<StocksPayload> {
    let conn = database::acquire()?;
    let cursor = conn
        .statement(STOCKS_SQL)
        .context("[ERR_ORACLE_STMT] Failed to build stocks query")?
        .fetch_array_size(ORACLE_FETCH_BATCH_SIZE)
        .prefetch_rows(ORACLE_FETCH_BATCH_SIZE)
        .build()
        .context("[ERR_ORACLE_STMT] Failed to prepare stocks query")?
        .query(&[])
        .context("[ERR_ORACLE_QUERY] Failed to execute stocks query")?;

    let headers: Vec<String> = cursor
        .columns()
        .iter()
        .map(|col| col.name().to_owned())
        .collect();
    let col_count = headers.len();

    if col_count == 0 {
        bail!("[ERR_ORACLE_QUERY] Stocks query returned no columns");
    }

    let mut headers_writer = csv::WriterBuilder::new()
        .flexible(true)
        .from_writer(Vec::new());
    headers_writer
        .write_record(&headers)
        .context("[ERR_CSV] Failed to write CSV headers")?;
    let headers_csv = String::from_utf8(
        headers_writer
            .into_inner()
            .context("[ERR_CSV] Failed to flush CSV headers")?,
    )
    .context("[ERR_CSV] CSV headers are not valid UTF-8")?;

    let mut rows_writer = csv::WriterBuilder::new()
        .flexible(true)
        .from_writer(Vec::new());
    let mut row_buf = vec![String::new(); col_count];
    let mut row_count = 0usize;

    for row_res in cursor {
        let row = row_res.context("[ERR_ORACLE_FETCH] Failed to fetch stock row")?;
        for (idx, slot) in row_buf.iter_mut().enumerate() {
            slot.clear();
            if let Some(val) = row
                .get::<Option<String>>(idx)
                .with_context(|| format!("[ERR_ORACLE_FETCH] Failed to read column index {idx}"))?
            {
                slot.push_str(&val);
            }
        }
        rows_writer
            .write_record(&row_buf)
            .context("[ERR_CSV] Failed to write CSV row")?;
        row_count += 1;
    }

    if row_count == 0 {
        bail!("[ERR_SYNC] Oracle query returned 0 rows; aborting SQLite update to preserve dataset");
    }

    let rows_csv = String::from_utf8(
        rows_writer
            .into_inner()
            .context("[ERR_CSV] Failed to flush CSV rows")?,
    )
    .context("[ERR_CSV] CSV rows are not valid UTF-8")?;

    Ok(StocksPayload {
        headers_csv,
        rows_csv,
        row_count,
        col_count,
    })
}
