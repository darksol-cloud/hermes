pub mod config;
pub mod dtn;
pub mod errors;

use config::{
    BgpConfig, BgpDaemonKind, DtnConfig, DtnDaemonKind, get_config_path, load_config,
    validate_config,
};
use errors::DaemonError;

use crate::dtn::ud3tn;

#[tokio::main]
async fn main() -> Result<(), DaemonError> {
    let config_path = get_config_path().await?;
    let config = load_config(config_path).await?;
    let validated_config = validate_config(&config).await?;

    dbg!(config);

    // Start the BGP routines
    match validated_config.bgp_daemon {
        BgpDaemonKind::Bird => match validated_config.bgp_config {
            BgpConfig::Bird(bird_conf) => {
                let socket = bird_conf.socket;
                let config = bird_conf.config;
                //bird::init(socket, config).await?;
            }
        },
    }

    // Start the DTN routines
    match validated_config.dtn_daemon {
        DtnDaemonKind::Ud3tn => match validated_config.dtn_config {
            DtnConfig::Ud3tn(ud3tn_conf) => {
                let socket = ud3tn_conf.socket;
                let secret = ud3tn_conf.secret;

                ud3tn::init_reader(socket.clone(), secret.clone()).await?;

                // Example usage of the writer. Will be called by event-driven BGP reader.
                /*
                use hermes::dtn::adapters::ud3tn::Ud3tn;

                let ud3tn_writer = ud3tn::init_writer(socket.clone(), secret.clone()).await?;
                let dtn_route = ud3tn::DtnRoutingInfo
                ud3tn::send(&mut ud3tn_writer, dtn_route).await?;
                */
            }
        },
    }

    Ok(())
}
