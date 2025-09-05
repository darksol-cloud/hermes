pub mod config;

use crate::config::{
    BgpConfigKind, BgpDaemonKind, DtnConfigKind, DtnDaemonKind, get_config_path, load_config,
    validate_config,
};
use hermes::bgp::{adapters::bird, interface::BgpDaemonReader};
use hermes::dtn::interface::DtnDaemonWriter;
use hermes::dtn::{adapters::ud3tn, interface::DtnDaemonReader};
use hermes::errors::DaemonError;

#[tokio::main]
async fn main() -> Result<(), DaemonError> {
    // Initialize logger.
    tracing_subscriber::fmt::init();

    let config_path = get_config_path().await?;
    let config = load_config(config_path).await?;
    let validated_config = validate_config(&config).await?;

    dbg!(config);

    // Start the BGP routines
    match validated_config.bgp_daemon {
        BgpDaemonKind::Bird => match validated_config.bgp_config {
            BgpConfigKind::Bird(bird_conf) => {
                let socket = bird_conf.socket;
                let config = bird_conf.config;
                let mut bird_reader = bird::BirdReader::new(socket, config).await?;

                bird_reader.init_reader().await?;
            }
        },
    }

    // Start the DTN routine
    /*    match validated_config.dtn_daemon {
        DtnDaemonKind::Ud3tn => match validated_config.dtn_config {
            DtnConfigKind::Ud3tn(ud3tn_conf) => {
                let mut ud3tn_reader =
                    ud3tn::Ud3tnReader::new(ud3tn_conf.socket, ud3tn_conf.secret).await?;

                ud3tn_reader.init_reader().await?;

                // Example usage of the writer. Will be called by event-driven BGP reader.
                /*
                use hermes::dtn::adapters::ud3tn::Ud3tn;

                let ud3tn_writer = ud3tn::init_writer(socket.clone(), secret.clone()).await?;
                let dtn_route = ud3tn::DtnRoutingInfo
                let mut ud3tn_writer =
                    ud3tn::Ud3tnWriter::new(ud3tn_conf.socket, ud3tn_conf.secret).await?;

                ud3tn_writer.init_writer().await?;
                ud3tn_writer.send(dtn_route)
                */
            }
        },
    }*/

    Ok(())
}
