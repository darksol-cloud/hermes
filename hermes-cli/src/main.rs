use clap::Parser;
use std::path::PathBuf;
use std::str::FromStr;

use hermes::bp::adapters::ud3tn::Ud3tnClient;
use hermes::bp::interface::{BpWriter, BpWriterDaemon};
use hermes::errors::DaemonError;
use hermes::types::{Cla, Eid, RouteReachInfo};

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

    /// uD3TN writer secret. Required (FIB control authentication type)
    #[arg(short = 'r', long)]
    reader_secret: String,

    /// uD3TN reader secret. Required (FIB control authentication type)
    #[arg(short = 'w', long)]
    writer_secret: String,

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
    let reader_secret = cli.reader_secret.clone();
    let writer_secret = cli.writer_secret.clone();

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
    let dtn_route = RouteReachInfo {
        eid: eid.clone(),
        cla: cla.clone(),
        reachable: true,
    };

    // Configure uD3TN AAPv2 writer client
    let mut ud3tn_client =
        Ud3tnClient::new(socket.clone(), reader_secret.clone(), writer_secret.clone()).await?;

    ud3tn_client.init_writer().await?;

    ud3tn_client.write(dtn_route).await?;

    Ok(())
}
