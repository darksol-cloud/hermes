pub mod config;

use std::str::FromStr;

use crate::config::{
    BgpConfigKind, BgpDaemonKind, BpConfigKind, BpDaemonKind, get_config_path, load_config,
    validate_config,
};
use hermes::bgp::interface::BgpWriter;
use hermes::bgp::{adapters::bird, interface::BgpReaderDaemon, interface::BgpWriterDaemon};
use hermes::bp::interface::BpWriterDaemon;
use hermes::bp::{adapters::ud3tn, interface::BpReaderDaemon};
use hermes::errors::DaemonError;
use hermes::types::{Eid, RouteReachInfo};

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

                //bird_reader.start_reader().await?;

                // Configure bgp reader client
                //bird_reader.init().await.map_err(|e| {
                //    DaemonError::InitializationError(format!(
                //        "Failed to initialize BIRD reader: {e}"
                //    ))
                //})?;

                let mut bird_writer = bird::BirdWriter::new(socket, config).await?;

                bird_writer.start_writer().await?;

                let rri = RouteReachInfo {
                    eid: Eid::from_str("ipn:4.2")?,
                    cla: hermes::types::Cla::from_str("mtcp:123.123.123.123")?,
                    reachable: true,
                };

                bird_writer.write(rri).await?;
            }
        },
    }

    // Start the DTN routine
    /*    match validated_config.dtn_daemon {
        BpDaemonKind::Ud3tn => match validated_config.dtn_config {
            BpConfigKind::Ud3tn(ud3tn_conf) => {
                let mut ud3tn_reader =
                    ud3tn::Ud3tnReader::new(ud3tn_conf.socket, ud3tn_conf.secret).await?;

                // Configure uD3TN AAPv2 reader client
                ud3tn_reader.init().await.map_err(|e| {
                    DaemonError::InitializationError(format!(
                        "Failed to initialize uD3TN reader: {e}"
                    ))
                })?; //TODO: Move this out (in main.rs) and init's def in daemon(?) (so that main can check
                //that both bgp and bp are init before launching)

                ud3tn_reader.start_reader().await?; //TODO: here map the error to a ud3tn reader
                                                   //daemon/thread failed: ... (e). Same 4 writer
                // Example usage of the writer. Will be called by event-driven BGP reader.
                /*
                use hermes::dtn::adapters::ud3tn::Ud3tn;

                let ud3tn_writer = ud3tn::start_writer(socket.clone(), secret.clone()).await?;
                let rri = ud3tn::RouteReachInfo
                let mut ud3tn_writer =
                    ud3tn::Ud3tnWriter::new(ud3tn_conf.socket, ud3tn_conf.secret).await?;

                ud3tn_writer.start_writer().await?;
                ud3tn_writer.send(rri)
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
