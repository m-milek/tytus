# Security model

Peers are honest but curious. They follow the protocol. They store data that they cannot decrypt. The owner's node is trusted.

## What peers can see

- Replica ciphertext and its size
- Opaque IDs
- The owner of each replica, and the number of replicas for each owner
- The time of each write and delete
- Node records: node name, node ID, salt and wrapped master key
- The member list: node names, node IDs, public node keys and addresses

## What peers cannot see or do

- Read object data, bucket names, object keys or metadata
- Change a replica without detection. Decryption fails on a changed chunk.

## Threats in scope

| Threat | Control |
|---|---|
| A peer reads replicas | Data, names and metadata are encrypted with keys that peers do not have. |
| A peer changes a replica | XChaCha20-Poly1305 authenticates each chunk. The node reads another replica. |
| A peer deletes or loses replicas | Every member holds a replica. Catch-up sends missing replicas to a node that joins or comes back online. |
| An attacker on the network between nodes | Mutual TLS with node keys. Only members can connect. |
| A peer guesses the passphrase offline from the node record | Argon2id makes each guess slow. A strong passphrase is necessary. |

## Threats out of scope

- A malicious peer, for example a peer that sends false node records.
- Theft of the owner's disk. The key file contains the master key. Use full-disk encryption.
- An attacker with access to the running owner's node.
- A member that admits malicious nodes with invite tokens.
- Traffic analysis of replication.
- TLS between S3 clients or the web UI and the owner's node. The node serves plain HTTP. Use a reverse proxy for TLS. Without TLS, object data and the passphrase cross the network in plaintext.
