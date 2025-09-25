# What is Hermes?

---

**Glossary:**

- BGP: Border Gateway Protocol
- BP: Bundle Protocol
- RRI: Route Reachability Information (an EID route and its associated state of reachability)

---

In Greek mythology, [Hermes](https://en.wikipedia.org/wiki/Hermes) is the messenger of the gods.
Likewise, the Hermes software provides an interface between BGP and BP implementations.

Hermes was made to enable BGP in DTNs.

Hermes enables BP and BGP implementations to share RRI by translating it from either one to the other using *adapters*.
Adapters are code modules inside Hermes that implement the mechanisms to retrieve or receive RRI and send RRI from either BGP or BP softwares external to Hermes.
This may mean establishing connections, implementing in-memory or external RRI storage, and much more - this is all specific to each adapter's implementation.
Hermes provides types and a generic interface that adapters follow to exchange RRI from one to the other.

Hermes itself runs as a daemon, configured with a [TOML](https://toml.io/en/)-format configuration file which specifies the BP and BGP adapters to run and their adapter-specific configuration.
The daemon simply runs and manages adapters in runtime threads.
