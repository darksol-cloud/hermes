use std::path::PathBuf;
use std::time::Duration;
use tracing::{error, info, warn};

use crate::{errors::BgpError, errors::DaemonError, types::BgpUpdateInfo};

pub mod errors;
pub mod socket;

use errors::BirdError;
//TODO: Review modules visibility

//TODO: Handle negative Ack AAPResponse (rn we assume it is always positive)

//TODO: Remove the unecessary &mut's

//TODO: Break this into multiple files, and make sure the interfaces are used properly (like not
//send just calling write and write doing all the hard work...) - All this to make sure it's
//simpler for adapter-devs.

/// Configuration of a reader client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct BirdReader {
    socket_stream: tokio::net::UnixStream,
    config_path: PathBuf,
    socket_path: PathBuf,
}
//TODO: should be pointers, the socket and config paths

/// Configuration of a writer client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct BirdWriter {
    socket_stream: tokio::net::UnixStream,
    config_path: PathBuf,
}
//TODO: should use only one struct that implements all. Less data dupe

/// BGP adapter interface implementation for BIRD
// Reader implementation
use crate::bgp::interface::{BgpDaemonReader, BgpInterfaceReader};

impl BirdReader {
    /// Instance a new BIRD reader client connection configuration with the given socket path and config
    pub async fn new(socket_path: PathBuf, config_path: PathBuf) -> Result<Self, BgpError> {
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
            config_path,
            socket_path,
        })
    }

    /// Initialize the reader connection to the BIRD AAPv2 socket with the given config
    pub(crate) async fn init(&mut self) -> Result<(), BgpError> {
        Ok(())
    }
}

#[async_trait::async_trait]
impl BgpInterfaceReader for BirdReader {
    async fn read(&mut self) -> Result<BgpUpdateInfo, BgpError> {
        let dtnrouteinfo = socket::read_birdc(self.socket_path.clone()).await?; //TODO: Bery
        //stupid clone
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
impl BgpDaemonReader for BirdReader {
    /// Prepares the uD3TN socket reader, and starts the loop to read DTN routing information from
    /// the AAPv2 interface
    async fn init_reader(&mut self) -> Result<(), DaemonError> {
        loop {
            // Read a route from the socket
            match self.read().await {
                Ok(route) => {
                    info!("Retrieved route from BIRD: {:?}", route);
                    //TODO: Call the Configured DTN hook here
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    }
}

// Writer implementation
use crate::bgp::interface::{BgpDaemonWriter, BgpInterfaceWriter};

impl BirdWriter {
    /// Instanciate a new BIRD writer client connection configuration with the given socket path and config
    //TODO: On all the constructor functions everywhere, change config param. to be a reference
    //(&PathBuf or whatever the path equivalent is). Same for other params that should not be
    //copied, are just read, and should be only passed as reference.
    pub async fn new(socket_path: PathBuf, config_path: PathBuf) -> Result<Self, BgpError> {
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
            config_path,
        })
    }

    /// Initialize the writer connection to the BIRD AAPv2 socket with the given config
    pub(crate) async fn init(&mut self) -> Result<(), BgpError> {
        Ok(())
    }
}

#[async_trait::async_trait]
impl BgpInterfaceWriter for BirdWriter {
    /// Send a Link message to the BIRD AAPv2 socket
    async fn write(&mut self, bgp_route: BgpUpdateInfo) -> Result<(), BgpError> {
        if bgp_route.reachable {
            // Send the route to BIRD
            socket::birdconf_write(
                &bgp_route.dtn_routing_info.eid,
                &bgp_route.dtn_routing_info.cla,
                self.config_path.clone(), //More bery shtuupid clone
            )
            .await?;
        } else {
            // Delete the route from BIRD
            socket::birdconf_remove(
                &bgp_route.dtn_routing_info.eid,
                &bgp_route.dtn_routing_info.cla,
                self.config_path.clone(), //And another one!
            )
            .await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl BgpDaemonWriter for BirdWriter {
    /// Prepares the uD3TN socket writer
    async fn init_writer(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 writer client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN writer: {e}"))
        })?;

        Ok(())
    }

    /// Sends DTN routing information through the writer client
    async fn send(&mut self, dtn_route: BgpUpdateInfo) -> Result<(), DaemonError> {
        self.write(dtn_route).await?;
        Ok(())
    }
}
