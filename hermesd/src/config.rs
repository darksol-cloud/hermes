use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

use crate::errors::DaemonError;

/// Represents the configuration file
#[derive(Debug, Deserialize)]
pub struct Config {
    bgp_daemon: BgpDaemonKind,
    dtn_daemon: DtnDaemonKind,
    bird: Option<BirdConf>,
    ud3tn: Option<Ud3tnConf>,
}

/// Supported BGP implementations
#[derive(Debug, Deserialize)]
enum BgpDaemonKind {
    #[serde(rename = "bird")]
    Bird,
}

/// Supported DTN implementations
#[derive(Debug, Deserialize)]
enum DtnDaemonKind {
    #[serde(rename = "ud3tn")]
    Ud3tn,
}

/// Configuration options for the BIRD daemon
#[derive(Debug, Deserialize)]
struct BirdConf {
    socket: PathBuf,
    config: PathBuf,
}

/// Configuration options for the uD3TN daemon
#[derive(Debug, Deserialize)]
struct Ud3tnConf {
    socket: PathBuf,
    secret: String,
}

/// Retrieves the configuration file path from the environment
pub(crate) fn get_config_path() -> Result<PathBuf, DaemonError> {
    let hermesd_config =
        env::var("HERMESD_CONFIG").unwrap_or_else(|_| "/etc/hermesd/config.toml".to_string());

    let config_path = PathBuf::from(hermesd_config);

    assert!(
        config_path.exists(),
        "hermesd config file does not exist at: {}",
        config_path.display()
    );

    Ok(config_path)
}

/// Deserializes the configuration file into a Config struct
pub(crate) fn load_config(config_path: PathBuf) -> Result<Config, DaemonError> {
    let file = fs::read(config_path.clone())
        .expect("Could not read config file")
        .iter()
        .map(|c| *c as char)
        .collect::<String>();

    toml::from_str::<Config>(&file).map_err(|e| DaemonError::ConfigParsingError(e.to_string()))
}

// TODO: make this DRY. This is code duplication, and adding more to it is dupe too.
/// Validates the configuration file
pub(crate) fn validate_config(config: &Config) -> Result<(), DaemonError> {
    if config.bgp_daemon.is_empty() && config.dtn_daemon.is_empty() {
        return Err(DaemonError::ConfigValidationError(
            "Exactly one BGP daemon and one DTN daemon must be specified".to_string(),
        ));
    }

    // Match BgpDaemonKind and DtnDaemonKind to check that the specified values in bgp_daemon and
    // dtn_daemon have a corresponding configuration section
    match config.bgp_daemon {
        BgpDaemonKind::Bird => {
            if config.bird.is_none() {
                return Err(DaemonError::ConfigValidationError(
                    "BGP daemon 'bird' specified but no BIRD configuration provided".to_string(),
                ));
            }
        }
    }

    match config.dtn_daemon {
        DtnDaemonKind::Ud3tn => {
            if config.ud3tn.is_none() {
                return Err(DaemonError::ConfigValidationError(
                    "DTN daemon 'ud3tn' specified but no uD3TN configuration provided".to_string(),
                ));
            }
        }
    }

    Ok(())
}
