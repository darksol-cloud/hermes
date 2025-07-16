# Hermes

A messenger between BIRD and uD3TN

To run the CLI from this directory, use:

```bash
cargo run -p hermes-cli -- --help
cargo run -p hermes-cli -- -e dtn://testnode/testsvc -s some/path/ud3tn.aap2.socket -x yoursecret -c mtcp:localhost:4225
```

To run the daemon from this directory, use:

```bash
HERMESD_CONFIG=./hermesd.toml cargo run -p hermesd
```
