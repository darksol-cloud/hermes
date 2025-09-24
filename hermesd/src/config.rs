use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

use hermes::errors::DaemonError;

/// TOML config file serde interface.
///
/// Represents the configuration file.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    bgp_daemon: BgpDaemonKind,
    bp_daemon: BpDaemonKind,
    bird: Option<BirdConf>,
    ud3tn: Option<Ud3tnConf>,
    // Add yours here TODO: Document this process in docs
}

/// TOML config file serde interface.
///
/// Supported BGP implementations.
#[derive(Debug, Clone, Deserialize)]
pub enum BgpDaemonKind {
    #[serde(rename = "bird")]
    Bird,
}

/// TOML config file serde interface.
///
/// Supported BP implementations.
#[derive(Debug, Clone, Deserialize)]
pub enum BpDaemonKind {
    #[serde(rename = "ud3tn")]
    Ud3tn,
}

/// TOML config file serde interface.
///
/// Configuration options for the BIRD daemon.
#[derive(Debug, Clone, Deserialize)]
pub struct BirdConf {
    pub socket: PathBuf,
    pub birdc: PathBuf,
    pub config: PathBuf,
}

/// TOML config file serde interface.
///
/// Configuration options for the uD3TN daemon.
#[derive(Debug, Clone, Deserialize)]
pub struct Ud3tnConf {
    pub socket: PathBuf,
    pub reader_secret: String,
    pub writer_secret: String,
}

/// Every possible BGP config variants.
#[derive(Debug)]
pub enum BgpConfigKind {
    Bird(BirdConf),
}

impl From<BirdConf> for BgpConfigKind {
    fn from(bird_conf: BirdConf) -> Self {
        BgpConfigKind::Bird(bird_conf)
    }
}

/// Every possible BP config variants.
#[derive(Debug)]
pub enum BpConfigKind {
    Ud3tn(Ud3tnConf),
}

impl From<Ud3tnConf> for BpConfigKind {
    fn from(ud3tn_conf: Ud3tnConf) -> Self {
        BpConfigKind::Ud3tn(ud3tn_conf)
    }
}

/// Final Hermes configuration.
#[derive(Debug)]
pub struct ValidatedConfig {
    pub bgp_daemon: BgpDaemonKind,
    pub bp_daemon: BpDaemonKind,
    pub bgp_config: BgpConfigKind,
    pub bp_config: BpConfigKind,
}

/// Retrieves the configuration file path from the environment.
pub(crate) async fn get_config_path() -> Result<PathBuf, DaemonError> {
    let hermesd_config =
        env::var("HERMESD_CONFIG").unwrap_or_else(|_| "/etc/hermesd/config.toml".to_string());

    let config_path = PathBuf::from(hermesd_config);

    // Return error if config file does not exist
    if !config_path.exists() {
        return Err(DaemonError::ConfigFileNotFound(
            config_path.to_string_lossy().to_string(),
        ));
    }

    Ok(config_path)
}

/// Deserializes the configuration file into a Config struct.
pub(crate) async fn load_config(config_path: PathBuf) -> Result<Config, DaemonError> {
    let file = fs::read(config_path.clone())
        .expect("Could not read config file")
        .iter()
        .map(|c| *c as char)
        .collect::<String>();

    toml::from_str::<Config>(&file).map_err(|e| DaemonError::ConfigParsingError(e.to_string()))
}

/// Validates the configuration file
///
/// Returns a valid config or an error if the configuration is invalid
//TODO: pass the configs as references instead of cloning them and making a new config
pub(crate) async fn validate_config(config: &Config) -> Result<ValidatedConfig, DaemonError> {
    // For a given daemon, ensure the corresponding configuration is defined and retrieve it
    let bgp_config: BgpConfigKind = match config.bgp_daemon {
        BgpDaemonKind::Bird => ensure_present("bird", &config.bird).await?.into(),
    };

    let bp_config: BpConfigKind = match config.bp_daemon {
        BpDaemonKind::Ud3tn => ensure_present("ud3tn", &config.ud3tn).await?.into(),
    };

    let validated_config = ValidatedConfig {
        bgp_daemon: config.bgp_daemon.clone(),
        bp_daemon: config.bp_daemon.clone(),
        bgp_config,
        bp_config,
    };

    Ok(validated_config)
}

/// Ensures that the specified configuration is present.
///
/// Returns the configuration if present, or an error if not.
async fn ensure_present<T>(kind: &str, config: &Option<T>) -> Result<T, DaemonError>
where
    T: Clone,
{
    if config.is_none() {
        Err(DaemonError::ConfigValidationError(format!(
            "'{kind}' specified but no configuration defined",
        )))
    } else {
        Ok(config.clone().unwrap())
    }
}
