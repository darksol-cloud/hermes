use async_trait::async_trait;
use std::path::PathBuf;

use crate::config::DtnConfigKind;
use hermes::dtn::adapters::ud3tn::Ud3tn;
use hermes::types::DtnRoutingInfo;

#[async_trait]
pub trait DtnInterface {
    /// The associated error type
    type Err;

    async fn new(dtn_config: DtnConfigKind) -> Result<Self, Self::Err>
    where
        Self: Sized;
    //TODO: FINISH THE NEW FUNCTION, and then you can impl it and move the reader and writer socket
    //inits in it. Same for in hermes, btw. It's implemented but not defined in the trait.

    /// Initializes the reader client connection to the DTN implementation
    /// The async reader is a loop that reads DTN routing information from the DTN implementation
    async fn init_reader(&mut self) -> Result<(), Self::Err>;

    /// Initializes the writer client connection to the DTN implementation
    /// This async writer sends DTN routing information to the DTN implementation
    async fn init_writer(&mut self) -> Result<DtnConfigKind, Self::Err>;

    /// Initializes the writer client connection to the DTN implementation
    /// This async writer sends DTN routing information to the DTN implementation
    async fn send(
        &mut self,
        ud3tn_writer: Ud3tn,
        dtn_route: DtnRoutingInfo,
    ) -> Result<DtnConfigKind, Self::Err>;
}

//TODO: This interface, and ConnectionConfigKind, are unused, and unfinished! (such as: a config
//struct to implement needs to be defined - is it necessary? I think so, because it would contain the arguments; and, are the muts necessary? are the
//arguements correct?)
//WARN: I THINK THE STRUCT THAT SHOULD IMPLEMENT THIS TRAIT ALREADY EXISTS, IT'S
//crate::config::Ud3tnConf
//// Which is a variant of the returned DtnConfigKind
