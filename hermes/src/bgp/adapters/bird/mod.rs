use std::path::PathBuf;

pub mod aap2;
pub mod daemon;
pub mod errors;
pub mod socket;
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
    config: PathBuf,
}

/// Configuration of a writer client connection to a uD3TN AAPv2 socket
#[derive(Debug)]
pub struct BirdWriter {
    socket_stream: tokio::net::UnixStream,
    config: PathBuf,
}
