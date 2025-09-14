use std::io::Result;
fn main() -> Result<()> {
    prost_build::compile_protos(
        &["./src/bp/adapters/ud3tn/proto/aap2.proto"],
        &["./src/bp/adapters/ud3tn/proto/"],
    )?;
    Ok(())
}
