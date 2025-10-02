# Possible improvements, known limitations and bugs

## Known bugs

### uD3TN adapter

- The uD3TN adapter currently does not properly handle Next Hop addresses.
  E.g. IPv4 addresses are handled as raw strings and not typed, meaning that an address that is valid for uD3TN but not for BIRD will not be converted in a valid format during the exchange.
  E.g. the star address '*', which is a valid IPv4 address identifier for uD3TN, will not be converted to a Next Hop recognizable by BIRD, and the route exchange will fail late, after the route has been written and when BIRD parses the config.

- The adapter receives the routes twice and receives them all everytime one route gets registered or deregistered with uD3TN.
  This is a bug in uD3TN that is being tracked in [this issue](https://gitlab.com/d3tn/ud3tn/-/issues/266).

## Known limitations

### BIRD and uD3TN adapters

The BIRD adapter requires the path to the `birdc` binary from BIRD so that it can run it, as well as read-write access to BIRD's config file, and to BIRD's control socket.

Likewise, the uD3TN adapter requires access to uD3TN's Unix socket.
It does not yet implement uD3TN's AAPv2 TCP connection, but a workaround is to run two `socat` to transmit the Unix socket through a TCP socket.

Apart from issues of file permissions, locations, ... This also means that containerized workloads need access to these resources.
This can be achieved using 'volumes' in Docker, or 'hostPath volumes' in Kubernetes.

Config files could also be exposed as Kubernetes configMaps or secrets.

## Future work

### BGP implementation and design

- Add EID attributes TLV to the NLRI and design them to support CLA ports and other possible attributes.

- Explicitly define first EID attributes.

- Change NLRI design to include CLs by which the EID is reachable as bitflags (one bit per available CL for this EID, standardize their flag number)?

- Exchange reachable CLA ports for the Next Hop with the EID's CLs.

### Adapters

- Improve init checks.
  E.g. don't just check that a path exists, check that it's the correct socket file, that the daemon behind it is alive, etc.

- Improve testing.
  [BIRD-tools netlab](https://gitlab.nic.cz/labs/bird-tools/-/tree/master/netlab) is a way BIRD is tested in different scenarios.
  See also GNS3, CORE network emulator, Scapy...

### Daemon

The config file paradigm is not as Cloud-native / Kubernetes friendly as using environment variables.
However configMaps, secrets and volumes offer workarounds.
This may or may not need improvement.

### Deployment

For testing and development purposes, the local deployment scheme can be improved.
VMs could be declared in a Vagrantfile or with similar tool.
These could then setup a Talos Kubernetes cluster or other environment.

### General design

Currently, These technologies are standalone and not integrated into Kubernetes primitives such as Gateway API implementations or CNI implementations.
This could be a research direction.
