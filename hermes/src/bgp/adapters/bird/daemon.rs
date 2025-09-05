use std::time::Duration;

use tracing::{error, info};

use super::BirdReader;
use super::BirdWriter;
use super::errors::BirdError;

use crate::{
    bgp::interface::{BgpDaemonReader, BgpDaemonWriter},
    bgp::interface::{BgpInterfaceReader, BgpInterfaceWriter},
    errors::BgpError,
    errors::DaemonError,
    types::BgpUpdateInfo,
};

#[async_trait::async_trait]
impl BgpDaemonReader for BirdReader {
    /// Prepares the uD3TN socket reader, and starts the loop to read DTN routing information from
    /// the AAPv2 interface
    async fn init_reader(&mut self) -> Result<(), DaemonError> {
        loop {
            // Read a route from the socket
            match self.read().await {
                Ok(route) => {
                    info!("Received route from BIRD: {:?}", route);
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
