use std::path::PathBuf;
use std::str::FromStr;
use tracing::{info, warn};

use super::BirdReader;
use super::BirdWriter;
use super::errors::BirdError;
use super::socket;
use super::socket::read_infofoobar;

use crate::{
    bgp::interface::{BgpInterfaceReader, BgpInterfaceWriter},
    errors::BgpError,
    types::{BgpUpdateInfo, Cla, Eid},
};

//TODO: Currently this code uses the socket.rs functions directly, retrieving varint length and
//stuff. Later an AAPv2 API will emerge from the socket.rs code, and this code should use that.

impl BirdReader {
    /// Instance a new BIRD reader client connection configuration with the given socket path and config
    pub async fn new(socket_path: PathBuf, config: PathBuf) -> Result<Self, BgpError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                BgpError::BirdError(BirdError::ConnectionError(format!(
                    "Failed to connect reader client to BIRD socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(BirdReader {
            socket_stream,
            config: config,
        })
    }

    /// Initialize the reader connection to the BIRD AAPv2 socket with the given config
    pub(crate) async fn init(&mut self) -> Result<(), BgpError> {
        Ok(())
    }
}

impl BirdWriter {
    /// Instanciate a new BIRD writer client connection configuration with the given socket path and config
    pub async fn new(socket_path: PathBuf, config: PathBuf) -> Result<Self, BgpError> {
        let socket_stream = tokio::net::UnixStream::connect(&socket_path)
            .await
            .map_err(|e| {
                BgpError::BirdError(BirdError::ConnectionError(format!(
                    "Failed to connect writer client to BIRD socket at {}: {}",
                    socket_path.display(),
                    e
                )))
            })?;

        Ok(BirdWriter {
            socket_stream,
            config,
        })
    }

    /// Initialize the writer connection to the BIRD AAPv2 socket with the given config
    pub(crate) async fn init(&mut self) -> Result<(), BgpError> {
        Ok(())
    }
}

#[async_trait::async_trait]
impl BgpInterfaceReader for BirdReader {
    async fn read(&mut self) -> Result<BgpUpdateInfo, BgpError> {
        let dtnrouteinfo = read_infofoobar().await?;
        Ok(BgpUpdateInfo {
            flags: 0b1000_0000,
            code: 14,
            afi: 23042,
            next_hop: dtnrouteinfo.cla.address.to_string(),
            dtn_routing_info: dtnrouteinfo,
            reachable: true,
        })
    }
}

#[async_trait::async_trait]
impl BgpInterfaceWriter for BirdWriter {
    /// Send a Link message to the BIRD AAPv2 socket
    async fn write(&mut self, bgp_route: BgpUpdateInfo) -> Result<(), BgpError> {
        Ok(())
    }
}
