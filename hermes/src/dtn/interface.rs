use crate::types::DtnRoutingInfo;
use async_trait::async_trait;

#[async_trait]
pub trait DtnInterface {
    /// The associated error type.
    type Err;

    /// Reads routing information from a DTN implementation.
    /// Returns an error if the routing information cannot be read.
    async fn read(&mut self) -> Result<DtnRoutingInfo, Self::Err>;

    /// Reads routing information from a DTN implementation.
    /// Returns an error if the routing information cannot be read.
    async fn write(&mut self, dtn_route: DtnRoutingInfo) -> Result<(), Self::Err>;
}
