//! Enabling compatibility between DTN and BGP implementations for sharing EID reachability information.
//!
//! Provides abstractions over connections to DTN & BGP daemons, EID reachability information, and
//! transfer of EID reachability information between the two.
//!
//! Note: Hermes does not remember the routes it sent over or removed from a peer in any way (not
//! even in memory), nor does it poll the configured daemons to know if they are already aware of a
//! given route. This means it assumes that a given route needs to be sent or removed from a
//! daemon. However, those features (route reachability information storage, storage checks...) can
//! be implemented at the adapter level in the adapter's structs.

//TODO: Activate this lint >:3
//#![deny(missing_docs)]

pub mod bgp;
pub mod bp;
pub mod errors;
pub mod types;

//TODO: Review modules visibility

//TODO: Remove the unecessary &mut's in the code

//TODO: Find and manage the .clone() and other cloning in the code

//TODO: make sure both BP and BGP are initialized before starting their daemons

//TODO: Add dots at end of docs comments?

//TODO: Replace all "route and reach. info." with "route reach info" or "RouteReachInfo". Also DTN
//route information or reach info or whatervs. "routing information" too.

//TODO: Add tracing in adapters such as ud3tn messages sending/sent, etc.

//TODO: Replace all PathBuf that don't get modified with &Path
