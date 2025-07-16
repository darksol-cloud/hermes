use serde::Deserialize;
use std::env;
use std::fs;
use std::path::PathBuf;

use crate::errors::DaemonError;

#[derive(Debug, Deserialize)]
pub struct Config {
    bgp_daemon: String,
    dtn_daemon: String,
    bird: Option<BirdConf>,
    ud3tn: Option<Ud3tnConf>,
}

#[derive(Debug, Deserialize)]
struct BirdConf {
    socket: PathBuf,
    config: PathBuf,
}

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

// Deserializes the configuration file into a Config struct
pub(crate) fn load_config(config_path: PathBuf) -> Result<Config, DaemonError> {
    let file = fs::read(config_path.clone())
        .expect("Could not read config file")
        .iter()
        .map(|c| *c as char)
        .collect::<String>();

    toml::from_str::<Config>(&file).map_err(|e| DaemonError::ConfigParsingError(e.to_string()))
}
