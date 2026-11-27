use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use oracledb::{Connection, Pool, PoolConfig};
use sqlx::Row;
use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions, SqliteSynchronous,
};

use crate::configuration::{Oracle as OracleConfig, Sqlite as SqliteConfig};

static ORACLE_POOL: OnceLock<Pool> = OnceLock::new();

/// Parâmetros de dimensionamento e saúde do pool de conexões Oracle.
#[derive(Debug, Clone, Copy)]
pub struct PoolOptions {
    pub min_connections: usize,
    pub max_connections: usize,
    pub connection_increment: usize,
    pub ping_interval: Option<Duration>,
    pub ping_timeout: Duration,
    pub stmt_cache_size: usize,
}

impl Default for PoolOptions {
    fn default() -> Self {
        Self {
            min_connections: 1,
            max_connections: 2,
            connection_increment: 1,
            ping_interval: Some(Duration::from_secs(60)),
            ping_timeout: Duration::from_secs(5),
            stmt_cache_size: 10,
        }
    }
}

/// Inicializa o pool global do Oracle usando a configuração carregada em `crate::configuration`.
pub fn init_pool() -> Result<&'static Pool> {
    init_pool_with(&crate::configuration::get().oracle, PoolOptions::default())
}

/// Inicializa o pool global com parâmetros customizados de dimensionamento.
pub fn init_pool_with(cfg: &OracleConfig, opts: PoolOptions) -> Result<&'static Pool> {
    let connect_string = cfg.connect_string();

    let pool_config = PoolConfig::default()
        .set_credentials(&cfg.user, &cfg.password)
        .set_min_connections(opts.min_connections)
        .set_max_connections(opts.max_connections)
        .set_connection_increment(opts.connection_increment)
        .set_ping_interval(opts.ping_interval)
        .set_ping_timeout(opts.ping_timeout)
        .set_stmtcachesize(opts.stmt_cache_size)
        .set_connect_string(&connect_string)
        .with_context(|| {
            format!("[ERR_ORACLE_CFG] Invalid Oracle connect string '{connect_string}'")
        })?;

    let pool = oracledb::create_pool(pool_config).with_context(|| {
        format!(
            "[ERR_ORACLE_POOL] Failed to create Oracle session pool for user '{}' on '{}'",
            cfg.user, connect_string
        )
    })?;

    ORACLE_POOL
        .set(pool)
        .map_err(|_| anyhow!("[ERR_ORACLE_POOL] database::init_pool() was called more than once"))?;

    Ok(get_pool())
}

/// Retorna a referência estática do pool de conexões Oracle.
#[inline]
pub fn get_pool() -> &'static Pool {
    ORACLE_POOL
        .get()
        .expect("database::init_pool() must be called before database::get_pool()")
}

/// Adquire uma conexão ativa do pool global Oracle.
/// Quando a `Connection` sai de escopo (`Drop`), ela retorna automaticamente ao pool.
#[inline]
pub fn acquire() -> Result<Connection> {
    get_pool()
        .acquire()
        .context("[ERR_ORACLE_CONN] Failed to acquire connection from Oracle pool")
}

/// Cria uma conexão avulsa (standalone) fora do pool, caso necessário em scripts pontuais.
#[allow(dead_code)]
pub fn connect_standalone(cfg: &OracleConfig) -> Result<Connection> {
    let connect_string = cfg.connect_string();

    let oracle_config = oracledb::Config::default()
        .set_credentials(&cfg.user, &cfg.password)
        .set_connect_string(&connect_string)
        .with_context(|| {
            format!("[ERR_ORACLE_CFG] Invalid Oracle connect string '{connect_string}'")
        })?;

    oracledb::connect(oracle_config).with_context(|| {
        format!(
            "[ERR_ORACLE_CONN] Failed to connect to Oracle at '{}' with user '{}'",
            connect_string, cfg.user
        )
    })
}

/// Resultado da gravação do dataset no SQLite (`kronos_labels.db`).
#[derive(Debug, Clone)]
pub enum UpsertOutcome {
    Created { id: String },
    Updated { id: String },
}

/// Abre o banco SQLite (`kronos_labels.db`) com as mesmas opções de WAL/timeout do `kronos_labels`
/// e garante que a tabela `datasets` exista.
pub async fn init_sqlite_pool(cfg: &SqliteConfig) -> Result<SqlitePool> {
    let db_path = cfg.db_path();
    if let Some(parent) = db_path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.is_dir()
    {
        bail!(
            "[ERR_SQLITE_INIT] Parent directory '{}' for '{}' does not exist",
            parent.display(),
            db_path.display()
        );
    }

    let options = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_secs(5))
        .pragma("cache_size", "-512")
        .statement_cache_capacity(16);

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .with_context(|| {
            format!(
                "[ERR_SQLITE_INIT] Failed to open SQLite database '{}'",
                db_path.display()
            )
        })?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS datasets (
            id TEXT PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            headers TEXT NOT NULL,
            rows TEXT NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        "#,
    )
    .execute(&pool)
    .await
    .context("[ERR_SQLITE_INIT] Failed to ensure 'datasets' table exists")?;

    Ok(pool)
}

/// Sobrescreve os dados do dataset identificado por `dataset_name` (case-insensitive),
/// preservando seu `id` original caso já exista, ou cria um novo registro caso não exista.
pub async fn upsert_dataset(
    pool: &SqlitePool,
    dataset_name: &str,
    headers_csv: &str,
    rows_csv: &str,
) -> Result<UpsertOutcome> {
    let mut tx = pool
        .begin()
        .await
        .context("[ERR_SQLITE_TX] Failed to begin SQLite transaction")?;

    let existing = sqlx::query(
        r#"
        SELECT id
        FROM datasets
        WHERE lower(name) = lower(?1)
        ORDER BY created_at ASC
        LIMIT 1
        "#,
    )
    .bind(dataset_name)
    .fetch_optional(&mut *tx)
    .await
    .context("[ERR_SQLITE_QUERY] Failed to look up existing dataset")?;

    let outcome = if let Some(row) = existing {
        let id: String = row.get("id");
        sqlx::query(
            r#"
            UPDATE datasets
            SET headers = ?1,
                rows = ?2,
                updated_at = CURRENT_TIMESTAMP
            WHERE id = ?3
            "#,
        )
        .bind(headers_csv)
        .bind(rows_csv)
        .bind(&id)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("[ERR_SQLITE_WRITE] Failed to update dataset '{id}'"))?;

        UpsertOutcome::Updated { id }
    } else {
        let id = dataset_name.to_owned();
        sqlx::query(
            r#"
            INSERT INTO datasets (id, name, headers, rows, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                headers = excluded.headers,
                rows = excluded.rows,
                updated_at = CURRENT_TIMESTAMP
            "#,
        )
        .bind(&id)
        .bind(dataset_name)
        .bind(headers_csv)
        .bind(rows_csv)
        .execute(&mut *tx)
        .await
        .with_context(|| format!("[ERR_SQLITE_WRITE] Failed to insert dataset '{id}'"))?;

        UpsertOutcome::Created { id }
    };

    tx.commit()
        .await
        .context("[ERR_SQLITE_TX] Failed to commit SQLite transaction")?;

    Ok(outcome)
}
