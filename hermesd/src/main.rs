pub mod config;

use hermes::bgp::interface::BgpWriter;
use std::str::FromStr;
use tracing::error;

use crate::config::{
    BgpConfigKind, BgpDaemonKind, BpConfigKind, BpDaemonKind, get_config_path, load_config,
    validate_config,
};
use config::ValidatedConfig;
use hermes::bgp::{adapters::bird, interface::BgpReaderDaemon, interface::BgpWriterDaemon};
use hermes::bp::interface::BpWriterDaemon;
use hermes::bp::interface::{BpReader, BpWriter};
use hermes::bp::{adapters::ud3tn, interface::BpReaderDaemon};
use hermes::errors::DaemonError;
use hermes::types::{Cla, Eid, RouteReachInfo};

async fn bgp_read_thread<T, X>(mut bgp_client: T, mut bp_client: X) -> Result<(), DaemonError>
where
    T: BgpReaderDaemon,
    X: BpWriter + std::marker::Send,
{
    bgp_client
        .start_reader(&mut bp_client)
        .await
        .map_err(|e| DaemonError::BgpDaemonStopped(e.to_string()))
}

async fn bp_read_thread<T, X>(mut bp_client: T, mut bgp_client: X) -> Result<(), DaemonError>
where
    T: BpReaderDaemon,
    X: BgpWriter + std::marker::Send,
{
    bp_client
        .start_reader(&mut bgp_client)
        .await
        .map_err(|e| DaemonError::BpDaemonStopped(e.to_string()))
}

#[tokio::main]
async fn main() -> Result<(), DaemonError> {
    // Initialize logger
    tracing_subscriber::fmt::init();

    // Parse configuration file
    let config_path = get_config_path().await?;
    let config = load_config(config_path).await?;
    let validated_config = validate_config(&config).await?;

    // Create the BGP and BP client configuration structs
    let mut bgp_client = match validated_config.bgp_config {
        BgpConfigKind::Bird(bird_conf) => {
            bird::BirdClient::new(bird_conf.socket, bird_conf.birdc, bird_conf.config).await?
        }
    };

    let mut bp_client = match validated_config.bp_config {
        BpConfigKind::Ud3tn(ud3tn_conf) => {
            ud3tn::Ud3tnClient::new(
                ud3tn_conf.socket,
                ud3tn_conf.reader_secret,
                ud3tn_conf.writer_secret,
            )
            .await?
        }
    };

    // Initialize both BGP and BP clients
    bgp_client.init_reader().await.map_err(|e| {
        DaemonError::InitializationError(format!("Failed to initialize BGP reader: {e}"))
    })?;
    bgp_client.init_writer().await.map_err(|e| {
        DaemonError::InitializationError(format!("Failed to initialize BGP writer: {e}"))
    })?;
    bp_client.init_reader().await.map_err(|e| {
        DaemonError::InitializationError(format!("Failed to initialize BP reader: {e}"))
    })?;
    bp_client.init_writer().await.map_err(|e| {
        DaemonError::InitializationError(format!("Failed to initialize BP writer: {e}"))
    })?;

    // Start the BGP and BP readers in separate runtime threads (=tokio tasks)
    let bp_task = tokio::spawn(bp_read_thread(bp_client.clone(), bgp_client.clone()));
    let bgp_task = tokio::spawn(bgp_read_thread(bgp_client.clone(), bp_client.clone()));

    // Spawn a Tokio task for each reader.
    // Shut down cleanly if either one crashes or stops.
    tokio::select! {
        res = bp_task => {
            match res {
                Ok(Ok(())) => error!("BP reader unexpectedly stopped cleanly"),
                Ok(Err(e)) => error!("BP reader returned with error: {:?}", e),
                Err(e) => error!("BP reader panicked: {:?}", e),
            }
        }
        res = bgp_task => {
            match res {
                Ok(Ok(())) => error!("BGP reader unexpectedly stopped cleanly"),
                Ok(Err(e)) => error!("BGP reader returned with error: {:?}", e),
                Err(e) => error!("BGP reader panicked: {:?}", e),
            }
        }
    }

    Err(DaemonError::HermesStopped(
        "A reader task crashed or stopped".to_string(),
    ))
}
