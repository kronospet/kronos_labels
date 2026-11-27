use std::num::{NonZeroU16, NonZeroU64};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Deserializer, de};

const DEFAULT_CONFIG_FILE: &str = "load_products.toml";
static CONFIG: OnceLock<Config> = OnceLock::new();

// =====================================================================
// ROOT CONFIG
// =====================================================================

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub oracle: Oracle,
    pub sqlite: Sqlite,
    pub service: Service,
}

// =====================================================================
// SECTIONS
// =====================================================================

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Oracle {
    #[serde(deserialize_with = "non_empty_trimmed")]
    pub host: String,
    #[serde(default = "default_oracle_port")]
    pub port: NonZeroU16,
    #[serde(deserialize_with = "non_empty_trimmed")]
    pub user: String,
    #[serde(deserialize_with = "non_empty_trimmed")]
    pub password: String,
    #[serde(deserialize_with = "non_empty_trimmed", default = "default_oracle_sid")]
    pub sid: String,
}

impl Oracle {
    /// Retorna a string de conexão no formato Easy Connect (`host:port/sid`).
    #[inline]
    pub fn connect_string(&self) -> String {
        format!("{}:{}/{}", self.host, self.port, self.sid)
    }
}

const fn default_oracle_port() -> NonZeroU16 {
    NonZeroU16::new(1521).unwrap()
}

fn default_oracle_sid() -> String {
    String::from("ORCL")
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Sqlite {
    #[serde(deserialize_with = "non_empty_trimmed")]
    pub db_dir: String,
    #[serde(
        deserialize_with = "non_empty_trimmed",
        default = "default_dataset_name"
    )]
    pub dataset_name: String,
}

impl Sqlite {
    #[inline]
    pub fn db_path(&self) -> &Path {
        Path::new(&self.db_dir)
    }
}

fn default_dataset_name() -> String {
    String::from("produtos")
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Service {
    /// Garante em tempo de parse que `interval` seja sempre `>= 1` (nunca 0 ou negativo).
    pub interval: NonZeroU64,
}

// =====================================================================
// SERDE HELPERS (Reutilizáveis para qualquer struct)
// =====================================================================

/// Deserializa uma `String`, remove espaços nas pontas (`.trim()`) e falha automaticamente
/// no parse do TOML (indicando linha/coluna e nome do campo) se estiver vazia.
fn non_empty_trimmed<'de, D>(deserializer: D) -> std::result::Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(de::Error::custom("field cannot be empty or whitespace"));
    }
    Ok(trimmed.to_owned())
}

// =====================================================================
// LIFECYCLE & GLOBAL ACCESS (`OnceLock`)
// =====================================================================

/// Carrega o arquivo `.toml` padrão, valida e armazena no `OnceLock` global.
pub fn init() -> Result<&'static Config> {
    init_from(DEFAULT_CONFIG_FILE)
}

/// Carrega a configuração a partir de um nome/caminho específico.
pub fn init_from(file_name: impl AsRef<Path>) -> Result<&'static Config> {
    if let Some(cfg) = CONFIG.get() {
        return Ok(cfg);
    }

    let path = resolve_config_path(file_name.as_ref())?;
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("[ERR_CONFIG] Failed to read '{}'", path.display()))?;

    let config = parse_str(&content)
        .with_context(|| format!("[ERR_CONFIG] Invalid configuration in '{}'", path.display()))?;

    CONFIG
        .set(config)
        .map_err(|_| anyhow::anyhow!("[ERR_CONFIG] configuration::init() called more than once"))?;

    Ok(get())
}

/// Faz o parse e validação a partir de uma string TOML (excelente para testes unitários).
pub fn parse_str(toml_content: &str) -> Result<Config> {
    let config: Config = toml::from_str(toml_content)?;
    Ok(config)
}

/// Retorna uma referência estática para a configuração carregada.
#[inline]
pub fn get() -> &'static Config {
    CONFIG
        .get()
        .expect("configuration::init() must be called before configuration::get()")
}

/// Procura o arquivo no diretório atual; se não encontrar, procura ao lado do executável.
fn resolve_config_path(file_name: &Path) -> Result<PathBuf> {
    if file_name.is_file() {
        return Ok(file_name.to_path_buf());
    }

    if let Ok(exe_path) = std::env::current_exe()
        && let Some(exe_dir) = exe_path.parent()
    {
        let fallback = exe_dir.join(file_name);
        if fallback.is_file() {
            return Ok(fallback);
        }
    }

    bail!(
        "[ERR_CONFIG] Configuration file '{}' not found in working directory or executable directory",
        file_name.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_TOML: &str = r#"
        [oracle]
        user = "KRONOS"
        password = "SECRET"
        host = "172.20.92.10"
        port = 1521
        sid = "DEBX"

        [sqlite]
        db_dir = 'C:\Kronos_TI\Apps\kronos_labels\kronos_labels.db'

        [service]
        interval = 3600
    "#;

    #[test]
    fn valid_toml_parses_and_applies_defaults() {
        let cfg = parse_str(BASE_TOML).expect("Should parse valid TOML");
        assert_eq!(cfg.oracle.port.get(), 1521);
        assert_eq!(
            cfg.sqlite.db_path(),
            Path::new(r"C:\Kronos_TI\Apps\kronos_labels\kronos_labels.db")
        );
        assert_eq!(cfg.sqlite.dataset_name, "produtos");
        assert_eq!(cfg.service.interval.get(), 3600);
    }

    #[test]
    fn rejects_empty_strings_or_zero_numbers_automatically() {
        let empty_host = BASE_TOML.replace("172.20.92.10", "   ");
        assert!(parse_str(&empty_host).is_err());

        let empty_db =
            BASE_TOML.replace(r"C:\Kronos_TI\Apps\kronos_labels\kronos_labels.db", "   ");
        assert!(parse_str(&empty_db).is_err());

        let zero_interval = BASE_TOML.replace("interval = 3600", "interval = 0");
        assert!(parse_str(&zero_interval).is_err());

        let typo_field = format!("{BASE_TOML}\nunknown_key = 123");
        assert!(parse_str(&typo_field).is_err());
    }
}
