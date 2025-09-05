use tracing::{error, info};

use super::Ud3tnReader;
use super::Ud3tnWriter;
use super::errors::Ud3tnError;

use crate::{
    dtn::interface::{DtnDaemonReader, DtnDaemonWriter},
    dtn::interface::{DtnInterfaceReader, DtnInterfaceWriter},
    errors::DaemonError,
    errors::DtnError,
    types::DtnRoutingInfo,
};

#[async_trait::async_trait]
impl DtnDaemonReader for Ud3tnReader {
    /// Prepares the uD3TN socket reader, and starts the loop to read DTN routing information from
    /// the AAPv2 interface
    async fn init_reader(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 reader client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN reader: {e}"))
        })?;

        loop {
            // Read a route from the socket
            match self.read().await {
                Ok(route) => {
                    info!("Received route from uD3TN: {:?}", route);
                    //TODO: Call the configured BGP (adapter's) hook (also rename the relevant code to adapter hooks)
                }
                //TODO: This is an error from the lib. But, if I don't use it here, do I ever use it?
                //I'd like it wrapped in the daemonerror.
                Err(DtnError::Ud3tnError(Ud3tnError::UnspecifiedLinkStatus)) => {
                    info!("Encountered link with unspecified status, ignoring"); // This is not
                    // really a daemonError though... right? What is it?
                    continue;
                }
                Err(e) => {
                    error!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
        }
    }
}

#[async_trait::async_trait]
impl DtnDaemonWriter for Ud3tnWriter {
    /// Prepares the uD3TN socket writer
    async fn init_writer(&mut self) -> Result<(), DaemonError> {
        // Configure uD3TN AAPv2 writer client
        self.init().await.map_err(|e| {
            DaemonError::InitializationError(format!("Failed to initialize uD3TN writer: {e}"))
        })?;

        Ok(())
    }

    /// Sends DTN routing information through the writer client
    async fn send(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), DaemonError> {
        self.write(dtn_route).await?;
        Ok(())
    }
}
