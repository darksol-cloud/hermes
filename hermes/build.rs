use std::io::Result;
fn main() -> Result<()> {
    prost_build::compile_protos(
        &["./src/dtn/adapters/ud3tn/proto/aap2.proto"],
        &["./src/dtn/adapters/ud3tn/proto/"],
    )?;
    Ok(())
}
