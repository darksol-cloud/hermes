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

## Local test setup

In this section, we are going to deploy the following using Docker and Docker Compose:

![Hermes deployment](images/hermes-deployment.svg)

Before deploying the containers, we need to set up some files and directories.
It is recommended to create a directory to contain the following test setup.

Run the following:

```bash
# Create the config files
touch hermesd-a.toml
touch hermesd-b.toml
touch bird-a.conf
touch bird-b.conf

# Create the sockets directories
mkdir sockets-a
mkdir sockets-b
```

Here's the **hermesd** configuration file for **Host A**, copy the following to the contents of `hermesd-a.toml`:

```toml
# Hermes configuration for Host A

bgp_daemon = "bird"
bp_daemon = "ud3tn"

[ud3tn]
socket = "/var/run/sockets-a/ud3tn-a.aap2.socket"
reader_secret = "some secret"
writer_secret = "some other secret"

[bird]
socket = "/var/run/sockets-a/bird-a.ctl"
birdc = "/bin/birdc"
config = "/etc/bird/bird-a.conf"
```

And here's the **hermesd** configuration file for **Host B**, copy the following to the contents of `hermesd-b.toml`:

```toml
# Hermes configuration for Host B

bgp_daemon = "bird"
bp_daemon = "ud3tn"

[ud3tn]
socket = "/var/run/sockets-b/ud3tn-b.aap2.socket"
reader_secret = "some secret"
writer_secret = "some other secret"

[bird]
socket = "/var/run/sockets-b/bird-b.ctl"
birdc = "/bin/birdc"
config = "/etc/bird/bird-b.conf"
```

Here's the **BIRD** configuration file for **Host A**, copy the following to the contents of `bird-a.conf`:

```c
log stderr all;
debug protocols all;
router id 62.168.0.1;

protocol device {}

eid table space;

protocol bgp {
 local as 65000;
 neighbor 172.32.0.12 as 65001;
 hold time 0;

 eid {
  import all;
  export all;
 };
}
```

And here's the **BIRD** configuration file for **Host B**, copy the following to the contents of `bird-b.conf`:

```c
log stderr all;
debug protocols all;
router id 62.168.0.2;

protocol device {}

eid table space;

protocol static {
 eid { export all; };
 route "ipn":"4.2" via 172.32.0.12; # via itself
}

protocol bgp {
 local as 65001;
 neighbor 172.32.0.11 as 65000;
 hold time 0;

 eid {
  import all;
  export all;
 };
}
```

One last step is to acquire the `birdc` binary.
Since the test setup runs on your device, it needs to be compiled for your platform.

Run the following in your test setup directory to fetch and compile BIRD:

```bash
git clone https://gitlab.nic.cz/labs/bird/-/tree/v3.1.4
cd bird
./configure
make
```

Retrieve the `birdc` binary back to your test setup directory:

```bash
mv ./birdc ../
```

Finally, here is the `docker-compose.yml` file used to deploy the test setup:

```yaml
services:

  # Host A
  hermes-a:
    image: hermes:1.0.0
    container_name: hermes-a
    networks:
      host-a:
        ipv4_address: 172.42.0.11
    volumes:
      # Hermes A config
      - ./hermesd-a.toml:/etc/hermesd/config.toml:ro

      # BIRD A config
      - ./bird-a.conf:/etc/bird/bird-a.conf

      # BIRD and uD3TN sockets
      - sockets-a:/var/run/sockets-a

      # birdc binary
      - ./birdc:/bin/birdc
    depends_on:
      ud3tn-a: # This healthcheck leaves some time for uD3TN **AND** BIRD to be ready for Hermes.
               # BIRD's container is too minimal to configure a Docker healthcheck.
        condition: service_healthy
    environment:
      RUST_LOG: debug
    command: "hermesd"

  bird-a:
    image: bird:3.1.2-dtn1.0.0
    container_name: bird-a
    networks:
      host-a:
        ipv4_address: 172.42.0.12
      birds-gateway: # This is a network for the BIRDs to connect, without an explicit gateway between net host-a and net host-b..
        ipv4_address: 172.32.0.11
    volumes:
      # BIRD A config and socket
      - ./bird-a.conf:/etc/bird/bird-a.conf:ro
      - sockets-a:/var/run/sockets-a
    command: "bird -c /etc/bird/bird-a.conf -s /var/run/sockets-a/bird-a.ctl -df"

  ud3tn-a:
    image: ud3tn:latest
    container_name: ud3tn-a
    networks:
      host-a:
        ipv4_address: 172.42.0.13
    volumes:
      # uD3TN A socket
      - sockets-a:/var/run/sockets-a
    healthcheck:
      test: ["CMD", "true"]
      timeout: 2s
      interval: 2s
      retries: 1
    command: "ud3tn --node-id dtn://a.dtn/ --aap-port 4242 --aap2-socket /var/run/sockets-a/ud3tn-a.aap2.socket --cla 'mtcp:*,4224'"

  # Host B
  hermes-b:
    image: hermes:1.0.0
    container_name: hermes-b
    networks:
      host-b:
        ipv4_address: 172.23.0.11
    volumes:
      # Hermes B config
      - ./hermesd-b.toml:/etc/hermesd/config.toml:ro

      # BIRD B config
      - ./bird-b.conf:/etc/bird/bird-b.conf

      # BIRD and uD3TN sockets
      - sockets-b:/var/run/sockets-b

      # birdc binary
      - ./birdc:/bin/birdc
    depends_on:
      ud3tn-b: # This healthcheck leaves some time for uD3TN **AND** BIRD to be ready for Hermes.
               # BIRD's container is too minimal to configure a Docker healthcheck.
        condition: service_healthy
    environment:
      RUST_LOG: debug
    command: "hermesd"

  bird-b:
    image: bird:3.1.2-dtn1.0.0
    container_name: bird-b
    networks:
      host-b:
        ipv4_address: 172.23.0.12
      birds-gateway: # This is a network for the BIRDs to connect, without an explicit gateway between net host-a and net host-b..
        ipv4_address: 172.32.0.12
    volumes:
      # BIRD B config and socket
      - ./bird-b.conf:/etc/bird/bird-b.conf:ro
      - sockets-b:/var/run/sockets-b
    command: "bird -c /etc/bird/bird-b.conf -s /var/run/sockets-b/bird-b.ctl -df"

  ud3tn-b:
    image: ud3tn:latest
    container_name: ud3tn-b
    networks:
      host-b:
        ipv4_address: 172.23.0.13
    volumes:
      # uD3TN B socket
      - sockets-b:/var/run/sockets-b
    healthcheck:
      test: ["CMD", "true"]
      timeout: 2s
      interval: 2s
      retries: 1
    command: "ud3tn --node-id dtn://b.dtn/ --aap-port 2323 --aap2-socket /var/run/sockets-b/ud3tn-b.aap2.socket --cla 'mtcp:*,2332'"

# Volumes and networks
volumes:
  sockets-a:
    driver: local
    driver_opts:
      type: none
      o: bind
      device: ./sockets-a
  sockets-b:
    driver: local
    driver_opts:
      type: none
      o: bind
      device: ./sockets-b

networks:
  host-a:
    driver: bridge
    ipam:
      config:
        - subnet: 172.42.0.0/16
  host-b:
    driver: bridge
    ipam:
      config:
        - subnet: 172.23.0.0/16
  birds-gateway:
    driver: bridge
    ipam:
      config:
        - subnet: 172.32.0.0/16
```

Copy it and run `docker compose up -d` in the same directory.

In this setup, **bird-b** sends EID "ipn:4.2" as reachable on host B to host A's **bird-a**.
This can be seen by looking at bird-b's logs: `docker logs bird-b`

We can see it received by looking at bird-a's logs: `docker logs bird-a`, or by using `birdc -s sockets-a/bird-a.ctl show route`

**hermes-a** should have retrieved the route from bird-a: `docker logs hermes-a`.

And in turn sent it to **ud3tn-a**: `docker logs ud3tn-a`, who fails to connect to the route, as the EID is not *actually* reachable.

Run `docker compose down -v` to stop everything and clean up.

> **NOTE:**
>
> This is setup is very complex locally, due to the use of sockets, BGP configurations, local paths to binaries and simulating different hosts.
> It is absolutely not recommended that you use this setup for anything other than a demonstration.

More explanations on the Docker setup:

Since this setup is deployed locally on the same host, we configure Docker to create two virtual networks to simulate two hosts.

There is a third network over which the BIRDs connect to each other. This is to prevent the need for a gateway to route between the two precedent networks.
Note that everything can absolutely be run in one network but that doesn't illustrate the expected use-case as well.

Moreover, since Hermes interfaces with uD3TN and BIRD using local UNIX sockets and BIRDs' configuration files, they are exposed in shared named volumes, and have different names to separate them by 'hosts'.
Hermes's BIRD adapter also takes the path to the `birdc` binary, which is why its path is exposed as a volume from the host.
