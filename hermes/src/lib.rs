//! Enabling compatibility between DTN and BGP implementations for sharing EID reachability information.
//!
//! Provides abstractions over connections to DTN & BGP daemons, EID reachability information, and
//! transfer of EID reachability information between the two.

//TODO: Activate this lint >:3
//#![deny(missing_docs)]

pub mod bgp;
pub mod dtn;
pub mod errors;
pub mod types;
