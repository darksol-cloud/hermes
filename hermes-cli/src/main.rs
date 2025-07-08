use clap::Parser;

use hermes::{Eid, UriScheme};

/// A CLI to propagate EID routing information to DTN protocol implementations.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// URI scheme
    #[arg(short, long)]
    scheme: UriScheme,

    /// EID value
    #[arg(short, long)]
    eid: Eid,

    /// Increase debug verbosity
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,
}

fn main() {
    let cli = Cli::parse();

    let eid = cli.eid.get_value();

    let scheme = match cli.scheme {
        UriScheme::Dtn => "dtn",
        UriScheme::Ipn => "ipn",
    };

    println!("{eid}");

    println!("{}", scheme);

    // You can see how many times a particular flag or argument occurred
    // Note, only flags can have multiple occurrences
    match cli.debug {
        0 => println!("Debug mode is off"),
        1 => println!("Debug mode is INFO"),
        2 => println!("Debug mode is WARN"),
        3 => println!("Debug mode is ERROR"),
        _ => println!("Debug more is DEBUG"),
    }

    // Continued program logic goes here...
}
