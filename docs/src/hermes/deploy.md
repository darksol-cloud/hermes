# Deploying to production

> **WARNING:**
> Hermes is not yet production-ready software. It lacks thorough testing or protocols in case of security breach, is buggy, its performance has not been evaluated, and it has no native monitoring interface, among other things.

## Required infrastructure and configurations

Hermes should be deployed locally alongside (for better security and performance) its BP and BGP daemons.

System and network requirements depend on the configured adapter, refer to their documentation.
You will find the documentation for the uD3TN BP adapter and the BIRD BP adapter down below.

## uD3TN adapter specifics

The uD3TN adapter is a BP adapter. Hermes configures it with the following:

```toml
bp_daemon = "ud3tn"

[ud3tn]
socket = "/var/run/ud3tn.aap2.socket"  # AAPv2 socket
reader_secret = "some secret"          # AAPv2 subscriber client secret
writer_secret = "some other secret"    # AAPv2 non-subscriber client secret
```

It exchanges AAPv2 protobuf messages through a UNIX socket created by uD3TN.

## BIRD adapter specifics

The BIRD adapter is a BGP adapter. Hermes configures it with the following:

```toml
bgp_daemon = "bird"

[bird]
socket = "/var/run/bird.ctl"    # Path to BIRD socket
birdc = "/bin/birdc"            # Path to birdc binary
config = "/etc/bird/bird.conf"  # Path to BIRD config file
```

It polls the BIRD socket every 5 seconds using the `birdc` binary to fetch routes.
It also writes routes in a static protocol block in the BIRD configuration file - the static protocol block does not have to be defined in advance.
If it is not defined, the adapter writes it to the configuration file alongside the route.

---

## Deploying Hermes

See Hermes's README.md file for information on building and using the software. The sections below describe more ways to deploy and test Hermes.

The following are tested with Hermes v1.0.1, which implements adapters for uD3TN and BIRD, which don't check that those daemons are running

It is suggested to **create a new empty directory for each test deployment** where to store related files.

I haven't Nix'ed everything, so here are some prerequisites:

- Git to clone the repos.
- Nix for building the softwares.

## No containers setup, testing Hermes v1.0.1 with uD3TN and BIRD

### Configuring and deploying everything

First, clone the repos:

```bash
git clone --depth 1 --branch v0.14.5 https://gitlab.com/d3tn/ud3tn.git
git clone --depth 1 --branch v1.0.1 https://github.com/darksol-cloud/hermes.git
git clone --depth 1 --branch v3.1.2-dtn1.0.0 https://github.com/darksol-cloud/bird.git
```

---

Let's setup and run uD3TN **in one terminal**:

```bash
cd ud3tn
git submodule update --init --recursive
nix-shell -p clang-tools cppcheck jansson llvmPackages.libcxxClang nixpkgs-fmt pandoc protobuf protoc-gen-doc python3Packages.flake8 python3Packages.pytest python3Packages.pytest-asyncio sqlite
make posix
build/posix/ud3tn --node-id dtn://a.dtn/ \
    --aap-port 4242 --aap2-socket ud3tn-a.aap2.socket \
    --cla "mtcp:*,4224"
```

---

Now let's setup BIRD **in another terminal**:

```bash
cd bird
nix-build nix/default.nix -A bird -o result
```

Create the BIRD config file:

```bash
cat > bird-a.conf <<'EOF'
log "bird.log" all;
debug protocols all;
router id 23.42.0.1;

protocol device {}

eid table space;

protocol bgp {
 local as 65000;
 neighbor 192.168.23.42 as 65001; # This address should not exist
 hold time 0;

 eid {
  import all;
  export all;
 };
}
EOF
```

Run BIRD and follow the logs:

```bash
./result/bin/bird -s bird.ctl -c bird-a.conf
tail -f bird.log
```

BIRD can't connect to a BGP peer because the neighbor address configured should not run another BIRD.
That's expected, we're not testing the BGP exchange here.

---

Finally, let's setup Hermes **in a third terminal**:

```bash
cd hermes
```

Create the hermesd config file:

```bash
cat > hermesd-a.toml <<'EOF'
bgp_daemon = "bird"
bp_daemon = "ud3tn"

[ud3tn]
socket = "../ud3tn/ud3tn-a.aap2.socket"
reader_secret = "some secret"
writer_secret = "some other secret"

[bird]
socket = "../bird/bird.ctl"
birdc = "../bird/result/bin/birdc"
config = "../bird/bird.conf"
EOF
```

Build and run hermesd:

```bash
nix-build default.nix -A hermes -o result
RUST_LOG=debug HERMESD_CONFIG=./hermesd-a.toml ./result/bin/hermesd
```

It should connect the uD3TN and BIRD adapters.

Then, the BIRD adapter looks for EID reachability information in BIRD every 5s, but can't find any (`Error reading route while parsing birdc output: no valid routes found in birdc output`).
That's expected, BIRD still has not registered any EID in its routing information base.

---

### Trying Hermes

**Now for the tests.**
We will first test that Hermes properly **retrieves a route from BIRD and sends it to uD3TN** in the form of a **Link message**.
However, we will **not** test that Hermes properly **receives a route from uD3TN and sends it to BIRD** in the form of a **static route in the BIRD configuration file** ; because this requires BIRD to be connected to another BGP peer, else the route wouldn't be accepted.
You will find instructions on how to set this up anyways below, and this is tested anyways in the Docker-based setup described in [Getting started](./getting-started.md).

> **NOTE:** A bug that should be noted in this version of Hermes is that it won't shut down (as it should) if either of the adapters fails (i.e. uD3TN or BIRD shuts down).

---

**In a fourth terminal**, we will configure a Link with uD3TN, Hermes will receive it, and write it to BIRD's config file, then tell BIRD to read it.

To configure a Link with uD3TN, we will use the aap2-configure-link Python CLI tool.
Configure your environment by running the following:

```bash
cd ud3tn
nix-shell -p python3
make virtualenv
source .venv/bin/activate
```

Then, configure the link:

```bash
aap2-configure-link --socket ud3tn-a.aap2.socket ipn:4.2 mtcp:127.0.0.1:1337
```

You will observe that absolutely nothing happens on the Hermes side, and that uD3TN continuously tries to poll the address.
That should happen if you haven't configured a second uD3TN peer listening on port 2323 locally.

However, if you restart Hermes you will see it retrieves the EID route (because this version of uD3TN only exchanges Links of unspecified status with newly registered FIB agents, which is a bug), of status 'unspecified', (since uD3TN-A is still trying to connect to it). That means it's not 'Up', so Hermes does not exchange it with BIRD.

We actually want to see Hermes in action, so we have to setup a second uD3TN peer.
Note that this is done by the Docker-based setup described in [Getting started](./getting-started.md).

**In a fifth terminal**, start a 'B' instance of uD3TN that listens on port 2323:

```bash
cd ud3tn
build/posix/ud3tn --node-id dtn://b.dtn/ \
    --aap-port 2323 --aap2-socket ud3tn-b.aap2.socket \
    --cla "mtcp:*,1337"
```

Now uD3TN-A will finally connect, and Hermes will receive it and 'send' it to BIRD (i.e. write it as a static route in the config file, and run birdc configure).

You should see in Hermes's logs the reception of the Link, writing to BIRD's config file, and reconfiguring BIRD.

If you open BIRD's config file, you will see the route defined as a static 'eid' route.

---

**More instructions for testing with BIRD locally:**

**In a sixth terminal**, we will write a static EID route in BIRD's configuration file and tell BIRD to read it:

```bash
cat >> bird/bird-a.conf <<'EOF'

protocol static {
 eid { export all; };
 route "ipn":"4.2" via 192.168.23.42;
}
EOF
./bird/result/bin/birdc -s bird/bird.ctl configure
```

You should see in the BIRD logs that the daemon gets reconfigured properly.
However, no routes were exchanged through BGP since our BIRD daemon is not connected to any peer (assuming there is no BGP peer at `192.168.23.42`)

If you connect another BIRD peer, you can run the `show route` and `show protocols all` birdc commands in an interactive birdc session to display more info.
To use birdc interactively, run `./bird/result/bin/birdc -s bird/bird.ctl`

If you want to do that, here's a peer configuration that you can adapt:

```
log "bird.log" all;
debug protocols all;
router id 23.42.0.2;

protocol device {}

eid table space;

protocol bgp {
 local as 65001;
 neighbor <address of first peer> as 65000;
 hold time 0;

 eid {
  import all;
  export all;
 };
}
```

You can configure the IP address ranges on your machine and run a second BIRD configured with an address reachable from the first BIRD.

This is already all setup using the Docker-based setup described in [Getting started](./getting-started.md) sets up two BIRDs and makes BIRD-B send an EID route through BGP to BIRD-A, where it is received by Hermes and exchanged with uD3TN.

Or you could run a second in a VM with its own IP in a virtual bridge, as is setup by default when using virt-manager on Linux.

Just make sure the BIRDs can reach each other via TCP (so that they can establish a BGP session and become 'BGP peers'), and that the 'via' address you give route (its Next Hop) is reachable by both BIRDs - such as the address of either BIRD.

## Running the BGP setup on Kubernetes

This section shows how to setup Hermes and BIRD as DaemonSets on the D3TN setup of a DARKSOL cluster.
Currently, These technologies are standalone and not integrated into Kubernetes primitives such as Gateway API implementations or CNI implementations.

> NOTE:
> This is very experimental, as Hermes and BIRD here are not fully configured with Kubernetes probes, and I did not consider having done enough research on running BIRD or other BGP daemons, on Kubernetes.

First, setup the cluster as per the current documentation: <https://github.com/darksol-cloud/d3tn/blob/infra/replace-lxd-with-k3d/d-gate/docs/testing-with-k3d.md>

Note that here, uD3TN is a Deployment, not a DaemonSet, and runs in the `default` namespace with no NetworkPolicies in place.
For simplicity, we will deploy Hermes and BIRD (as DaemonSets) in the `default` namespace too.

Because of the current limitations of the workarounds Hermes uses to exchange routes with BIRD and uD3TN (access to their Unix sockets and BIRD's config file is required), we have to use hostPath volumes, that is an existing directory in the node's filesystem.
It should be noted that this type of volume is per-node, and not cleaned-up on pod death.

Here we will use only one for everything (Unix sockets, BIRD config), for the sake simplicity.

Let's first create the directory on the host, and the BIRD config file, in a setup similar to that of the [Getting started](./getting-started.md):

```bash
mkdir -p /var/run/shared/
cat > bird-a.conf <<'EOF'
log "bird.log" all;
debug protocols all;
router id 23.42.0.1;

protocol device {}

eid table space;

protocol bgp {
 local as 65000;
 neighbor 172.16.10.10 as 65001; # Depends on Pods/Svc CIDR, network config/AS choices, you can also assign static IPs
 hold time 0;

 eid {
  import all;
  export all;
 };
}
EOF
```

Then create the BIRD DaemonSet.
The configmap is mounted as a volume to the default BIRD config file path.
There is another volume volume mounted to store

```yaml
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: bird
  namespace: default
spec:
  selector:
    matchLabels:
      name: bird
  template:
    metadata:
      labels:
        name: bird
    spec:
      tolerations:
      # these tolerations are to have the daemonset runnable on control plane nodes
      # remove them if your control plane nodes should not run pods
      - key: node-role.kubernetes.io/control-plane
        operator: Exists
        effect: NoSchedule
      - key: node-role.kubernetes.io/master
        operator: Exists
        effect: NoSchedule
      containers:
      - name: bird
        image: <local registry - ghcr.io>/bird:3.1.2-dtn1.0.0
        command: ["bird"]
        args: ["-c", "/var/run/shared/bird.conf", "-s", "/var/run/shared/bird.ctl"]
        volumeMounts:
        - name: shared
          mountPath: /var/run/shared/
      volumes:
      - name: shared
        hostPath:
          path: /var/run/shared/
          type: DirectoryOrCreate
```

In a similar fashion to what is done here with BIRD, uD3TN has to mount the `shared` volume and create its Unix socket there.

For Hermes, we don't need to put the config file in a shared volume.
If it didn't contain any secrets, we would put it in a ConfigMap.
But it does, so we will create a Secret in the `default` namespace like so:

```bash
kubectl create -n default secret generic hermes-config --from-file=config/path/hermes.toml
```

Finally, below creates a Hermes DaemonSet:

```yaml
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: hermes
  namespace: default
spec:
  selector:
    matchLabels:
      name: hermes
  template:
    metadata:
      labels:
        name: hermes
    spec:
      tolerations:
      # these tolerations are to have the daemonset runnable on control plane nodes
      # remove them if your control plane nodes should not run pods
      - key: node-role.kubernetes.io/control-plane
        operator: Exists
        effect: NoSchedule
      - key: node-role.kubernetes.io/master
        operator: Exists
        effect: NoSchedule
      containers:
      - name: hermes
        image: <local registry - ghcr.io>/hermes:1.0.1
        command: ["hermes"]
        volumeMounts:
          - name: hermes-config
            mountPath: /etc/hermes/config.toml
            subPath: config.toml
            readOnly: true
      volumes:
      - name: hermes-config
        secret:
          secretName: hermes-config
```
