# Hermes

A messenger between BGP and BP implementations.

Hermes enables compatibility between DTN and BGP implementations for sharing EID reachability information.

Note: Hermes does not remember the routes it sent over or removed from a peer in any way (not
even in memory), nor does it poll the configured daemons to know if they are already aware of a
given route.
This means it assumes that a given route needs to be sent or removed from a
daemon.
However, those features (route reachability information storage, storage checks...) can
be implemented at the adapter level in the adapter's structs.

To run the CLI from this directory, use:

## Building Hermes

### With `cargo`

From this README's directory:

```bash
cargo build -r --all
```

The build output is in `./target/`.

### With Nix

From this README's directory:

You can build either the software binaries, or a container image:

```bash
# Build the software
nix-build default.nix -A hermes

# Or build a container image
nix-build default.nix -A image
```

In either case, the build output is `./result`.

## Using Hermes

To run the daemon, use:

```bash
RUST_LOG=error HERMESD_CONFIG=./hermesd.toml hermesd
```

If `HERMESD_CONFIG` is not given, the path is assumed to be `/etc/hermesd/config.toml`.

More logging levels (by order of increasing verbosity): 'error', 'warn', 'info', 'debug', 'trace'.

To use the built container image with Docker:

```
# Load the built container image
docker load < result

# The image will appear as hermes:<semver>
docker images
REPOSITORY   TAG       IMAGE ID       CREATED        SIZE
hermes       1.0.0     89b40bf509f5   55 years ago   53.8MB

# Run the container with our own configuration file
docker run -v ./hermesd.toml:/etc/hermesd/config.toml hermes:1.0.0 

# Run the container with our own configuration file, but with a different path than /etc/hermesd/config.toml in the container filesystem
docker run -e HERMESD_CONFIG=./etc/hermesd-in.toml -v ./hermesd.toml:/etc/hermesd-in.toml hermes:1.0.0
```

## Development

To run the daemon from this README's directory, use:

```bash
RUST_LOG=debug HERMESD_CONFIG=./hermesd.toml cargo run -p hermesd
```

The CLI is useful for manual troubleshooting.

To run the CLI from this README's directory, use:

```bash
cargo run -p hermes-cli -- --help
RUST_LOG=debug cargo run -p hermes-cli -- -e dtn://testnode/testsvc -s some/path/ud3tn.aap2.socket -r readersecret -w writersecret -c mtcp:localhost:4225
```
