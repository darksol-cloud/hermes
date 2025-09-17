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

/*
async fn bgp_write_thread<X>(mut bgp_client: X) -> Result<(), DaemonError>
where
    X: BgpWriterDaemon,
{
    bgp_client
        .start_writer()
        .await
        .map_err(|e| DaemonError::BgpDaemonStopped(e.to_string()))
}
*/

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

/*
async fn bp_write_thread<X>(mut bp_client: X) -> Result<(), DaemonError>
where
    X: BpWriterDaemon,
{
    bp_client
        .start_writer()
        .await
        .map_err(|e| DaemonError::BpDaemonStopped(e.to_string()))
}
*/

#[tokio::main]
async fn main() -> Result<(), DaemonError> {
    // Initialize logger
    tracing_subscriber::fmt::init();

    // Parse configuration file
    let config_path = get_config_path().await?;
    let config = load_config(config_path).await?;
    let validated_config = validate_config(&config).await?;

    // Create the BGP and BP client configuration structs
    let mut bgp_client = match &validated_config.bgp_config {
        BgpConfigKind::Bird(bird_conf) => {
            bird::BirdClient::new(&bird_conf.socket, &bird_conf.config).await?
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

    // Start the BGP and BP threads in separate threads
    let (res_bgp_read, res_bp_read) = tokio::join!(
        bgp_read_thread(bgp_client.clone(), bp_client.clone()), //TODO: Sad cloning.
        bp_read_thread(bp_client.clone(), bgp_client.clone()),
    );
    //TODO: Make Hermes stop every thread if any thread returns with an error. There's already
    //error types for that.

    // Return thread errors if any
    res_bgp_read?;
    res_bp_read?;

    Err(DaemonError::HermesStopped(
        "All threads have stopped".to_string(),
    ))?
}
