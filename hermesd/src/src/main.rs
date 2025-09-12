pub mod config;

use std::str::FromStr;

use crate::config::{
    BgpConfigKind, BgpDaemonKind, DtnConfigKind, DtnDaemonKind, get_config_path, load_config,
    validate_config,
};
use hermes::bgp::interface::BgpWriter;
use hermes::bgp::{adapters::bird, interface::BgpReaderDaemon, interface::BgpWriterDaemon};
use hermes::dtn::interface::DtnDaemonWriter;
use hermes::dtn::{adapters::ud3tn, interface::DtnDaemonReader};
use hermes::errors::DaemonError;
use hermes::types::{BgpUpdateInfo, DtnRoutingInfo, Eid};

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
                let mut bird_reader = bird::BirdReader::new(socket.clone(), config.clone()).await?;

                //bird_reader.init_reader().await?;

                let mut bird_writer = bird::BirdWriter::new(socket, config).await?;

                bird_writer.init_writer().await?;

                let dtnrouteinfo = DtnRoutingInfo {
                    eid: Eid::from_str("ipn:4.2")?,
                    cla: hermes::types::Cla::from_str("mtcp:123.123.123.123")?,
                    reachable: true,
                };

                let bgp_route = BgpUpdateInfo {
                    flags: 0b1000_0000,
                    code: 14,
                    afi: 23042,
                    next_hop: dtnrouteinfo.cla.address.to_string(),
                    dtn_routing_info: dtnrouteinfo,
                    reachable: true,
                };

                bird_writer.write(bgp_route).await?;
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

    Err(DaemonError::DaemonStopped)
}

/*
* USE TOKIO JOIN *
use tokio::time::{sleep, Duration};

async fn poller1() {
    loop {
        println!("Poller 1 running");
        sleep(Duration::from_secs(1)).await;
    }
}

async fn poller2() {
    loop {
        println!("Poller 2 running");
        sleep(Duration::from_secs(2)).await;
    }
}

#[tokio::main]
async fn main() {
    tokio::join!(
        poller1(),
        poller2(),
    );
}
*/
