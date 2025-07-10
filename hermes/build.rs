use std::io::Result;
fn main() -> Result<()> {
    prost_build::compile_protos(&["proto/aap2.proto"], &["proto/"])?;
    Ok(())
}
