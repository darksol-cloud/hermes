use clap::Parser;
use std::path::PathBuf;
use std::str::FromStr;

use hermes::dtn::adapters::ud3tn::Ud3tn;
use hermes::dtn::adapters::ud3tn::errors::Ud3tnError;
use hermes::dtn::interface::DtnInterface;
use hermes::errors::DtnError;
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
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,
}

#[tokio::main]
async fn main() -> Result<(), DtnError> {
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
    let mut ud3tn_writer = Ud3tn::new(socket.clone(), secret.clone(), false).await;

    ud3tn_writer.init().await?;

    ud3tn_writer.write(dtn_route).await?;

    // Working reader client code, left as a reference for the daemon implementation
    /*
        // Configure uD3TN AAPv2 reader client
        let mut ud3tn_reader = Ud3tn::new(socket.clone(), secret.clone(), true).await;

        ud3tn_reader.init().await?;

        loop {
            match ud3tn_reader.read().await {
                Ok(route) => {
                    dbg!(route);
                }
                Err(Ud3tnError::UnspecifiedLinkStatus) => {
                    println!("Encountered link with unspecified status, ignoring");
                    continue;
                }
                Err(e) => {
                    println!("Error reading route: {e}");
                    return Err(e.into());
                }
            }
        }
    */
    Ok(())
}
