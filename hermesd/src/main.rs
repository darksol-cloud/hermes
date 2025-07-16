use config::{get_config_path, load_config};
use errors::DaemonError;

pub mod config;
pub mod errors;

#[tokio::main]
async fn main() -> Result<(), DaemonError> {
    let config_path = get_config_path()?;
    let config = load_config(config_path)?;

    dbg!(config);

    Ok(())
}
