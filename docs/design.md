# Design

## Nodes and owners

- A node has one owner ([#5](https://github.com/PUT-CS/tytus/issues/5)).
- The owner selects a node name. The node name is unique in the group.
- A node name has 1 to 64 characters: ASCII letters, digits, `-` and `_`. Node names are case-sensitive, so `alice` and `Alice` are different nodes.
- A passphrase has 15 to 1024 characters after NFC.
- A node without an owner accepts one setup request. The first setup request sets the node name and the passphrase.
- The `nodes` table holds the node records of this node and of its peers. The `node` table holds the node ID of this node.
- Sessions are in memory. A restart of the node ends all sessions.
- A session ends 7 days after the login. The session cookie is `HttpOnly` and `SameSite=Strict`. The `secure_cookies` setting adds `Secure`.
- The node runs one Argon2id derivation at a time. A setup or login request during another derivation gets `429`.
- Each node has an Ed25519 keypair, the node key ([#18](https://github.com/PUT-CS/tytus/issues/18)).
- Nodes connect with mutual TLS. Each node uses its Ed25519 key as a self-signed certificate. A node accepts a connection only if the public key is in the member list.

## Group membership

[#18](https://github.com/PUT-CS/tytus/issues/18)

- A member makes a single-use invite token. The token contains the address of the member.
- Each node sets its address in the config file.
- The member that accepts a new node sends the member list to all members.
- An offline member gets the list when it connects again.
- The member rejects a join if the node name is already in the group.
- Each node records the last time that it saw each member ([#19](https://github.com/PUT-CS/tytus/issues/19)).

## Storage

- Each object is one file in the data directory. The file name is the opaque ID ([#8](https://github.com/PUT-CS/tytus/issues/8)).
- The node writes to a temporary file, then renames it.
- The checksum of the write is the etag.
- The index is in SQLite ([#4](https://github.com/PUT-CS/tytus/issues/4)). It maps bucket and key to opaque ID, and holds size, content type, etag and user metadata.
- Names and metadata in the index are encrypted ([#16](https://github.com/PUT-CS/tytus/issues/16)).
- Each replica has an encrypted index record with its bucket, key and metadata. A new node uses these records to make the index again.

## S3 API

The node accepts path-style URLs only. Errors are S3 XML error responses. The node serves the S3 API and the web UI over plain HTTP. A reverse proxy provides TLS.

Supported operations:

- PutObject, GetObject with `Range`, HeadObject, DeleteObject ([#9](https://github.com/PUT-CS/tytus/issues/9))
- ListObjectsV2 with `prefix`, `delimiter` and pagination ([#10](https://github.com/PUT-CS/tytus/issues/10))
- CreateBucket, DeleteBucket, ListBuckets, HeadBucket ([#11](https://github.com/PUT-CS/tytus/issues/11))
- Multipart upload ([#12](https://github.com/PUT-CS/tytus/issues/12))

Authentication:

- SigV4 with the `Authorization` header and a signed payload hash ([#13](https://github.com/PUT-CS/tytus/issues/13)). The README lists the SigV4 modes that the node does not support.
- The owner can have more than one access key ([#14](https://github.com/PUT-CS/tytus/issues/14)).
- The node shows the secret one time, when it makes the key.
- The master key encrypts the stored secrets.

## Web UI

[#3](https://github.com/PUT-CS/tytus/issues/3)

- The server binary contains the built UI. A release build needs `tytus-ui/dist`.
- The UI is at `/ui/`. The node sends `/ui/` paths that are not files to `index.html`.
- The UI uses a JSON API at `/api/v1/`.
- `GET /api/v1/setup` returns `is_set_up`. The UI uses it to show the setup page or the login page.
- Only `health`, `setup`, `login` and `logout` work without a session. Other API requests without a valid session get `401`.
- `GET /api/v1/session` returns `204` with a valid session. The UI uses it to check the login.
- The bucket names `ui` and `api` are reserved.

## Encryption

[#15](https://github.com/PUT-CS/tytus/issues/15)

- All object data is encrypted at rest.
- The local file and the replicas have the same format. The node sends the local file to peers without a change.
- Each object has a random data key.
- The data key encrypts the object with XChaCha20-Poly1305 in fixed-size chunks.
- The master key wraps the data key.
- The first byte of the ciphertext is the format version.

## Keys

- Each owner has a random master key ([#17](https://github.com/PUT-CS/tytus/issues/17)).
- Argon2id makes a key from the passphrase and a random salt. This key wraps the master key.
- The node converts the passphrase to Unicode NFC before Argon2id, so the same passphrase typed on different systems gives the same key.
- The Argon2id parameters are 128 MiB of memory, 3 passes and 1 lane. All nodes use the same parameters. The node record does not store them.
- XChaCha20-Poly1305 wraps the master key with a random nonce. The node ID is the associated data, so a wrapped master key does not unwrap in the record of another node.
- Each wrap uses a new salt and a new nonce.
- The node record contains the node name, node ID, salt and wrapped master key.
- Every member holds every node record ([#24](https://github.com/PUT-CS/tytus/issues/24)).
- The passphrase is the login password ([#5](https://github.com/PUT-CS/tytus/issues/5)). The node does not store a password hash. A login needs only the passphrase.
- A login is correct if the master key unwraps.
- After the setup or a login, the node writes the master key to the key file. After a reboot, the node reads the master key from the key file.
- The key file contains a format version, the node ID and the master key. The node writes it to a temporary file with mode `0600`, then renames it.
- At startup, the node stops if the node ID in the key file is not the node ID of this node.
- A logout does not delete the key file.
- A passphrase change wraps the master key again and sends the new node record to the peers.
- `PUT /api/v1/passphrase` needs a session and the old passphrase. The master key does not change, so the key file does not change.
- A rename changes only the node record.

## Replication

[#21](https://github.com/PUT-CS/tytus/issues/21)

- A PUT returns after the local write.
- The replication queue is in SQLite.
- The node sends each object to the first N members in its rendezvous ranking. N is the replication factor.
- The node skips members that have no free quota.
- Each owner sets the quota for peer data on their node.

```mermaid
sequenceDiagram
    participant C as S3 client
    participant O as Owner's node
    participant P as Peers (first N in ranking)
    C->>O: PUT /bucket/key
    O->>O: Encrypt with new data key
    O->>O: Write file, update index, add to queue
    O-->>C: 200 OK
    O->>P: Store replica (peer API)
    P-->>O: Stored
```

### Reads

[#27](https://github.com/PUT-CS/tytus/issues/27)

- S3 clients connect only to the owner's node.
- If the local file is not available, the node gets the replica from a peer and decrypts it locally.
- To find a replica, the node asks members in ranking order until a member has it.

### Re-replication

[#22](https://github.com/PUT-CS/tytus/issues/22)

- If a peer is offline for longer than the threshold, its replicas go to the next members in the ranking.
- The default threshold is 24 hours.
- Any node that holds a replica can copy it.
- When the peer comes back, the nodes delete the replicas above N.
- When a node joins, the nodes move replicas to match the new ranking.

```mermaid
flowchart TD
    A[Peer offline] --> B{Offline longer than threshold?}
    B -- No --> A
    B -- Yes --> C[Replica holders copy replicas to next members in ranking]
    C --> D[Peer comes back]
    D --> E[Delete replicas above N]
```

### Deletes

[#23](https://github.com/PUT-CS/tytus/issues/23)

- Peers reconcile periodically. A peer compares its replicas with the owner's index and deletes the replicas of deleted objects.
- Re-replication can copy a deleted object before the next reconcile. The next reconcile deletes it.

## Recovery

[#29](https://github.com/PUT-CS/tytus/issues/29)

The owner sets up a new node, joins the group with an invite token and logs in. The new node has a new node key. It keeps the node name and the node ID.

```mermaid
sequenceDiagram
    participant N as New node
    participant P as Any peer
    N->>P: Join with invite token
    P-->>N: Member list
    N->>P: Get node record for node name
    P-->>N: Node record
    N->>N: Argon2id(passphrase, salt), unwrap master key
    N->>N: Write key file
    N->>P: Get index records of the owner
    P-->>N: Encrypted index records
    N->>N: Decrypt records, make index
    N->>P: Fetch replica when the owner reads an object
    P-->>N: Encrypted object
```

## Configuration

[#25](https://github.com/PUT-CS/tytus/issues/25)

- The node reads all settings from a TOML file.
- `TYTUS_CONFIG` gives the path. It is the only environment variable that the node reads.
- The default path is `./tytus.toml`.
- If the file does not exist, the node writes a default config and starts.
- The node rejects unknown keys and validates all values at startup.
- A relative path in the config starts from the working directory. The image sets the working directory to `/data`.
