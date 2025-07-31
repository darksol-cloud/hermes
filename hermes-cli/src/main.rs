use clap::Parser;
use std::path::PathBuf;
use std::str::FromStr;

use hermes::dtn::adapters::ud3tn::Ud3tnWriter;
use hermes::dtn::interface::{DtnDaemonWriter, DtnInterfaceWriter};
use hermes::errors::DaemonError;
use hermes::types::{Cla, DtnRoutingInfo, Eid};

/// A CLI to propagate EID routing information to DTN protocol implementations.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// EID of the next-hop node, with URI scheme. E.g. ipn:5.1, dtn:none, dtn://node/, dtn://node/svc
    #[arg(short, long)]
    eid: String,

    /// CLA ID and CLA-specific address to reach the next-hop bundle node. E.g. "mtcp:*,4224", "mtcp:localhost:4225" (??)
    #[arg(short, long)]
    cla: String,

    /// uD3TN AAPv2 socket path
    #[arg(short, long)]
    socket: PathBuf,

    /// uD3TN secret. Required (FIB control authentication type)
    #[arg(short = 'x', long)]
    secret: String,

    /// Increase debug verbosity
    //TODO: This does nothing yet, currently tracing with env-filter is used
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,
}

#[tokio::main]
async fn main() -> Result<(), DaemonError> {
    // Initialize logger.
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    let eid = Eid::from_str(&cli.eid).expect("Failed to parse EID URI");
    let cla = Cla::from_str(&cli.cla).expect("Failed to parse CLA");
    let socket = cli.socket;
    let secret = cli.secret.clone();

    println!("EID: {eid}");
    println!("CLA: {cla}");
    println!("Socket path: {}", socket.display());

    // You can see how many times a particular flag or argument occurred
    // Note, only flags can have multiple occurrences
    match cli.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is INFO"),
        2 => println!("Debug mode is WARN"),
        3 => println!("Debug mode is ERROR"),
        _ => println!("Debug more is DEBUG"),
    }

    // The new route to propagate
    let dtn_route = DtnRoutingInfo {
        eid: eid.clone(),
        cla: cla.clone(),
        reachable: true,
    };

    // Configure uD3TN AAPv2 writer client
    let mut ud3tn_writer = Ud3tnWriter::new(socket.clone(), secret.clone()).await?;

    ud3tn_writer.init_writer().await?;

    ud3tn_writer.write(dtn_route).await?;

    Ok(())
}
