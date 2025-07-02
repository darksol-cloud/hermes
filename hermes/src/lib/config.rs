/// Parse the configuration file (the daemon's or the cli's/ I haven't defined how they work yet)
use clap::Parser;

#[derive(Clone, Parser)]
pub struct Config {
    /// The address to bind the gRPC server to
    #[clap(
        short,
        long,
        default_value = "[::1]:50051",
        help = "The address to bind the gRPC server to"
    )]
    pub addr: String,
}
