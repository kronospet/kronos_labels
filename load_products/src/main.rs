mod configuration;
mod database;
mod logging;
mod sync;

use anyhow::Result;
use tokio::time::{self, Duration, MissedTickBehavior};
use tracing::{error, info};

use crate::database::UpsertOutcome;

#[tokio::main]
async fn main() -> Result<()> {
    let _log_guard = logging::init();

    let cfg = configuration::init()?;

    info!(
        oracle = %cfg.oracle.connect_string(),
        user = %cfg.oracle.user,
        "Initializing Oracle connection pool..."
    );
    database::init_pool()?;

    info!(
        db_dir = %cfg.sqlite.db_dir,
        dataset = %cfg.sqlite.dataset_name,
        "Initializing SQLite connection pool..."
    );
    let sqlite_pool = database::init_sqlite_pool(&cfg.sqlite).await?;

    let interval_secs = cfg.service.interval.get();
    let mut interval = time::interval(Duration::from_secs(interval_secs));
    interval.set_missed_tick_behavior(MissedTickBehavior::Skip);

    info!(
        interval_secs,
        dataset = %cfg.sqlite.dataset_name,
        "Product sync service started"
    );

    loop {
        tokio::select! {
            _ = interval.tick() => {
                info!(dataset = %cfg.sqlite.dataset_name, "Starting product sync cycle...");
                match sync::sync_products(&sqlite_pool, &cfg.sqlite.dataset_name).await {
                    Ok(stats) => {
                        let (action, id) = match &stats.outcome {
                            UpsertOutcome::Created { id } => ("created", id.as_str()),
                            UpsertOutcome::Updated { id } => ("updated", id.as_str()),
                        };
                        info!(
                            action,
                            dataset_id = id,
                            rows = stats.row_count,
                            cols = stats.col_count,
                            elapsed_ms = stats.elapsed.as_millis() as u64,
                            "Product sync completed"
                        );
                    }
                    Err(err) => {
                        error!("Failed to sync products: {err:#}");
                    }
                }
            }
            signal = tokio::signal::ctrl_c() => {
                match signal {
                    Ok(()) => info!("Shutdown signal received, stopping service..."),
                    Err(err) => error!("Failed to listen for shutdown signal: {err:#}"),
                }
                break;
            }
        }
    }

    sqlite_pool.close().await;
    info!("Service stopped");
    Ok(())
}
