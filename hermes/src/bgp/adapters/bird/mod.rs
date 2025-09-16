//! BGP adapter interface implementation for BIRD.

use std::path::PathBuf;
use std::time::Duration;
use tracing::{error, info, warn};

use crate::{errors::BgpError, errors::DaemonError, types::RouteReachInfo};

pub mod errors;
pub mod plug;

use errors::BirdError;
//TODO: Review modules visibility

/// Configuration of a BIRD client connection to a local birdc socket and BIRD configuration file.
#[derive(Debug, Clone)]
pub struct BirdClient {
    socket_path: PathBuf,
    config_path: PathBuf,
}
//TODO: should be pointers, the socket and config paths

impl BirdClient {
    /// Instanciates a new BIRD client connection configuration struct with the given socket path
    /// and config path.
    //TODO: On all the constructor functions everywhere, change config param. to be a reference
    //(&PathBuf or whatever the path equivalent is). Same for other params that should not be
    //copied, are just read, and should be only passed as reference.
    pub async fn new(socket_path: PathBuf, config_path: PathBuf) -> Result<Self, BgpError> {
        Ok(BirdClient {
            socket_path,
            config_path,
        })
    }
}

// Reader implementation
use crate::bgp::interface::{BgpReader, BgpReaderDaemon};

#[async_trait::async_trait]
impl BgpReader for BirdClient {
    /// Reads routing information from BIRD, using a birdc binary and a pre-initialized BirdClient
    /// client struct.
    ///
    /// Returns the corresponding route and associated reachability information.
    ///
    /// Returns an error if the routing information cannot be read.
    async fn read(&mut self) -> Result<RouteReachInfo, BgpError> {
        let rri = plug::read_birdc(self.socket_path.clone()).await?; //TODO: Bery
        //stupid clone
        Ok(rri)
    }
}

#[async_trait::async_trait]
impl BgpReaderDaemon for BirdClient {
    /// Initializes the reader client connection to BIRD. This reader daemon implementation starts
    /// a loop that reads route reachability information using a birdc binary and its socket
    /// defined in the pre-initialized BirdClient struct, then calls the corresponding BP writer
    /// hook to send the route reachability information to the BP implementation.
    async fn start_reader(&mut self) -> Result<(), DaemonError> {
        loop {
            // Read a route from the socket
            match self.read().await {
                Ok(route) => {
                    info!("Retrieved route from BIRD: {:?}", route);
                    //TODO: Call the Configured DTN hook here, via a Hermes function.
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    }

    /// There is no connection to initialize to start reading route reachability information from
    /// BIRD.
    async fn init_reader(&mut self) -> Result<(), BgpError> {
        Ok(())
    }
}

// Writer implementation
use crate::bgp::interface::{BgpWriter, BgpWriterDaemon};

#[async_trait::async_trait]
impl BgpWriter for BirdClient {
    /// Sends routing information to BIRD by writing to its configuration file, using a
    /// pre-initialized BirdClient client struct, and a route reachability information struct.
    ///
    /// Returns an error if the routing information cannot be sent.
    async fn write(&mut self, route: RouteReachInfo) -> Result<(), BgpError> {
        if route.reachable {
            // Send the route to BIRD
            plug::birdconf_write(
                &route.eid,
                &route.cla,
                self.config_path.clone(), //More bery shtuupid clone
            )
            .await?;
        } else {
            // Delete the route from BIRD
            plug::birdconf_remove(
                &route.eid,
                &route.cla,
                self.config_path.clone(), //And another one!
            )
            .await?;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl BgpWriterDaemon for BirdClient {
    /// There is no dedicated long-lived async task initialized here like there is for the BIRD
    /// reader daemon, so there is no procedure to start. Writing route reachability information to
    /// BIRD is simply done by calling the .write() method on Ud3tnWriter.
    async fn start_writer(&mut self) -> Result<(), DaemonError> {
        Ok(())
    }

    /// There is no connection to initialize to start sending route reachability information to
    /// BIRD.
    async fn init_writer(&mut self) -> Result<(), BgpError> {
        Ok(())
    }
}
