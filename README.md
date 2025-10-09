# Hermes

A messenger between BGP and BP implementations.

Hermes enables compatibility between BP and BGP implementations to share EID reachability information.

Note: Hermes itself does not remember the routes it sent over or removed from a peer in any way (not even in memory), nor does it poll the configured daemons to know if they are already aware of a given route.
This means it assumes that a given route needs to be sent or removed from a daemon.
However, those features (route reachability information storage, storage checks...) can be implemented at the adapter level (such as in the adapter's structs).

## Documentation

You will find in this README quick ways to build and run Hermes, which is a guide best suited for developers.
For a getting started and more deployment options, read the documentation.
It is made available at `localhost:3000` by running `mdbook serve` from the `docs/` directory.

[Here](https://rust-lang.github.io/mdBook/guide/installation.html) is the official installation guide for mdbook.

## Deploying Hermes

### Environment variables

The daemon uses the following environment variables:

- `RUST_LOG`: specifies logging verbosity.
  By order of increasing verbosity: `info`, `warn`, `error`, `debug`, `trace`.
- `HERMESD_CONFIG`: specifies the path of the daemon's configuration file.
  If `HERMESD_CONFIG` is not given, the path is assumed to be `/etc/hermesd/config.toml`.

### With Docker

From this README's directory:

```bash
# Run the container with our own configuration file and specify the log level
docker run -v ./hermesd.toml:/etc/hermesd/config.toml:ro -e RUST_LOG=info hermes:1.0.0

# Run the container with our own configuration file, but with a different path than /etc/hermesd/config.toml in the container's filesystem
docker run -e HERMESD_CONFIG=/etc/hermesd.toml -v ./hermesd.toml:/etc/hermesd.toml:ro hermes:1.0.0
```

## Building Hermes

### With Nix

From this README's directory:

You can build either the software binaries, or a container image:

```bash
# Build the software
nix-build default.nix -A hermes -o result

# Or build a container image
nix-build default.nix -A image -o hermes.tar.gz

# You could then load the built container image into Docker
docker load < hermes.tar.gz
```

In either case, the build output is `./result`.

### With `cargo`

You will need the following software dependencies:

- [protoc](https://protobuf.dev/installation/) Protobuf compiler

To build Hermes, run the following from this README's directory to build the binaries:

```bash
cargo build -r --all
```

The build output is in `./target/`.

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

## License

    This program is free software; you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation; either version 2 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program; if not, see <https://www.gnu.org/licenses/>.
