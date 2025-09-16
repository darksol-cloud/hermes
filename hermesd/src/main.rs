pub mod config;

use std::str::FromStr;

use crate::config::{
    BgpConfigKind, BgpDaemonKind, BpConfigKind, BpDaemonKind, get_config_path, load_config,
    validate_config,
};
use config::ValidatedConfig;
use hermes::bgp::interface::{BgpReader, BgpWriter};
use hermes::bgp::{adapters::bird, interface::BgpReaderDaemon, interface::BgpWriterDaemon};
use hermes::bp::interface::BpWriterDaemon;
use hermes::bp::{adapters::ud3tn, interface::BpReaderDaemon};
use hermes::errors::DaemonError;
use hermes::types::{Eid, RouteReachInfo};

async fn bgp_read_thread<T>(mut bgp_client: T) -> Result<(), DaemonError>
where
    T: BgpReaderDaemon,
{
    bgp_client
        .start_reader()
        .await
        .map_err(|e| DaemonError::BgpDaemonStopped(e.to_string()))
}

async fn bgp_write_thread<T>(mut bgp_client: T) -> Result<(), DaemonError>
where
    T: BgpWriterDaemon,
{
    bgp_client
        .start_writer()
        .await
        .map_err(|e| DaemonError::BgpDaemonStopped(e.to_string()))
}

async fn bp_read_thread<T>(mut bp_client: T) -> Result<(), DaemonError>
where
    T: BpReaderDaemon,
{
    bp_client
        .start_reader()
        .await
        .map_err(|e| DaemonError::BpDaemonStopped(e.to_string()))
}

async fn bp_write_thread<T>(mut bp_client: T) -> Result<(), DaemonError>
where
    T: BpWriterDaemon,
{
    bp_client
        .start_writer()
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
    bp_client.init_writer().await.map_err(|e| {
        DaemonError::InitializationError(format!("Failed to initialize BP reader: {e}"))
    })?;
    bp_client.init_writer().await.map_err(|e| {
        DaemonError::InitializationError(format!("Failed to initialize BP writer: {e}"))
    })?;

    // Start the BGP and BP threads in separate threads
    let (res_bgp_read, res_bgp_write, res_bp_read, res_bp_write) = tokio::join!(
        bgp_read_thread(bgp_client.clone()), //TODO: Sad cloning.
        bgp_write_thread(bgp_client),
        bp_read_thread(bp_client.clone()),
        bp_write_thread(bp_client)
    );
    //TODO: Make Hermes stop every thread if any thread returns with an error. There's already
    //error types for that.

    // Return thread errors if any
    res_bgp_read?;
    res_bgp_write?;
    res_bp_read?;
    res_bp_write?;

    //TODO:
    // Once this is coded, code the way of linking each adapter's reader to the other's writer.

    Err(DaemonError::HermesStopped(
        "All threads have stopped".to_string(),
    ))?
}
