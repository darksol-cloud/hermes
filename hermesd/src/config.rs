use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

use hermes::errors::DaemonError;

/// TOML config file serde interface
/// Represents the configuration file
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    bgp_daemon: BgpDaemonKind,
    dtn_daemon: DtnDaemonKind,
    bird: Option<BirdConf>,
    ud3tn: Option<Ud3tnConf>,
    // Add yours here TODO: Document this process in docs
}

/// TOML config file serde interface
/// Supported BGP implementations
#[derive(Debug, Clone, Deserialize)]
pub enum BgpDaemonKind {
    #[serde(rename = "bird")]
    Bird,
}

/// TOML config file serde interface
/// Supported DTN implementations
#[derive(Debug, Clone, Deserialize)]
pub enum DtnDaemonKind {
    #[serde(rename = "ud3tn")]
    Ud3tn,
}

/// TOML config file serde interface
/// Configuration options for the BIRD daemon
#[derive(Debug, Clone, Deserialize)]
pub struct BirdConf {
    pub socket: PathBuf,
    pub config: PathBuf,
}

/// TOML config file serde interface
/// Configuration options for the uD3TN daemon
#[derive(Debug, Clone, Deserialize)]
pub struct Ud3tnConf {
    pub socket: PathBuf,
    pub secret: String,
}

/// Every possible BGP config variants
#[derive(Debug)]
pub enum BgpConfigKind {
    Bird(BirdConf),
}

impl From<BirdConf> for BgpConfigKind {
    fn from(bird_conf: BirdConf) -> Self {
        BgpConfigKind::Bird(bird_conf)
    }
}

/// Every possible DTN config variants
#[derive(Debug)]
pub enum DtnConfigKind {
    Ud3tn(Ud3tnConf),
}

impl From<Ud3tnConf> for DtnConfigKind {
    fn from(ud3tn_conf: Ud3tnConf) -> Self {
        DtnConfigKind::Ud3tn(ud3tn_conf)
    }
}

/// Final Hermes configuration
#[derive(Debug)]
pub struct ValidatedConfig {
    pub bgp_daemon: BgpDaemonKind,
    pub dtn_daemon: DtnDaemonKind,
    pub bgp_config: BgpConfigKind,
    pub dtn_config: DtnConfigKind,
}

/// Retrieves the configuration file path from the environment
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

/// Deserializes the configuration file into a Config struct
pub(crate) async fn load_config(config_path: PathBuf) -> Result<Config, DaemonError> {
    let file = fs::read(config_path.clone())
        .expect("Could not read config file")
        .iter()
        .map(|c| *c as char)
        .collect::<String>();

    toml::from_str::<Config>(&file).map_err(|e| DaemonError::ConfigParsingError(e.to_string()))
}

// TODO: make this DRY. This is code duplication, and adding more to it is dupe too.
/// Validates the configuration file
/// Returns a valid config or an error if the configuration is invalid
//TODO: pass the configs as references instead of cloning them and making a new config
pub(crate) async fn validate_config(config: &Config) -> Result<ValidatedConfig, DaemonError> {
    let mut validated_config = ValidatedConfig {
        bgp_daemon: config.bgp_daemon.clone(),
        dtn_daemon: config.dtn_daemon.clone(),
        bgp_config: BgpConfigKind::Bird(BirdConf {
            socket: PathBuf::new(),
            config: PathBuf::new(),
        }),
        dtn_config: DtnConfigKind::Ud3tn(Ud3tnConf {
            socket: PathBuf::new(),
            secret: String::new(),
        }),
    };

    // For a given daemon, ensure the corresponding configuration is defined
    match config.bgp_daemon {
        BgpDaemonKind::Bird => {
            validated_config.bgp_config = ensure_present("bird", &config.bird).await?.into();
        }
    };

    match config.dtn_daemon {
        DtnDaemonKind::Ud3tn => {
            validated_config.dtn_config = ensure_present("ud3tn", &config.ud3tn).await?.into()
        }
    };

    return Ok(validated_config);
}

/// Ensures that the specified configuration is present
/// Returns the configuration if present, or an error if not
async fn ensure_present<T>(kind: &str, config: &Option<T>) -> Result<T, DaemonError>
where
    T: Clone, //TODO: Make sure this is a DtnConfig or BgpConfig
{
    if config.is_none() {
        Err(DaemonError::ConfigValidationError(format!(
            "'{}' specified but no configuration defined",
            kind
        )))
    } else {
        Ok(config.clone().unwrap())
    }
}
