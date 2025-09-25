# Getting started

In this chapter you will learn the fundamentals of deploying Hermes, as well as deploy a test setup locally.

## Environment variables

The Hermes daemon hermesd uses the following environment variables:

- `RUST_LOG`: specifies logging verbosity.
  By order of increasing verbosity: `info`, `warn`, `error`, `debug`, `trace`.
- `HERMESD_CONFIG`: specifies the path of the daemon's configuration file.
  If `HERMESD_CONFIG` is not given, the path is assumed to be `/etc/hermesd/config.toml`.

## Configuration file

hermesd's configuration file file is in [TOML](https://toml.io/en/) format.
Below is an example with inline explanations.

```toml
# Example hermesd configuration

# Specify the adapters to use
bgp_daemon = "bird"
bp_daemon = "ud3tn"

# Configure the uD3TN adapter with its adapter-specific parameters
[ud3tn]
socket = "/socket/path/ud3tn.aap2.socket"
reader_secret = "some secret"
writer_secret = "some other secret"

# Configure the BIRD adapter in the same manner
[bird]
socket = "/tmp/bird.ctl"
birdc = "/usr/bin/birdc"
config = "/etc/bird/bird.conf"
```

This configures the following:

![Hermes architecture](images/hermes-arch.svg)
