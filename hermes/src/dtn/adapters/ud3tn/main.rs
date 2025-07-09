mod reader;
mod writer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let socket_path = "/tmp/aap.sock";

    match args.get(1).map(|s| s.as_str()) {
        Some("reader") => reader::run(socket_path).await?,
        Some("writer") => writer::run(socket_path).await?,
        _ => println!("Usage: {} [reader|writer]", args[0]),
    }

    Ok(())
}

