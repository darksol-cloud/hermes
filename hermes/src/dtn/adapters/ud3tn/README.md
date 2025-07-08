Tokio's UNIX IPC socket

PROST

<https://d3tn.gitlab.io/ud3tn/aap20/>

> All data sent via the AAP 2.0 socket are encapsulated into Protobuf-serialized messages. Those may either be of the type AAPMessage (sent by the Initiator) or AAPResponse (sent by the responder after receiving an AAPMessage). Every message is preceded on the wire by a Protobuf varint encoding its length (using NanoPB's PB_ENCODE_DELIMITED flag). After opening the connection, before the initial "Welcome" message, the Server (µD3TN) additionally sends the byte 0x2F to signal incompatibility to old AAP v1 clients.

> An AAPMessage may contain one of the different message types that are defined in the following sub-sections. The AAPResponse issued by the peer after receiving an AAPMessage always contains a ResponseStatus. The "valid responses" indicated below typically refer to a value of the ResponseStatus enum that is part of the AAPResponse message.
