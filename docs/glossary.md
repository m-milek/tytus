# Glossary

## Nodes and the group

| Term | Meaning |
|---|---|
| Node | One running tytus server with its data directory. A node stores the **owner**'s **objects** and the **replicas** of its **peers**. |
| Owner | The one user of a **node**. A **node** has exactly one owner. |
| Node name | The name that the **owner** picks for the **node**. It is unique in the **group**. The **owner** can change it. |
| Node ID | A random UUID v4 for each **node**. It does not change after a rename or a recovery. |
| Node key | The Ed25519 keypair of a **node**. **Peers** use the public key to authenticate the **node**. A recovery makes a new node key. |
| Group | The **nodes** that store **replicas** for each other. New **nodes** can join at any time. |
| Member | A **node** in the **group**. |
| Peer | Another **member**, from the view of one **node**. |
| Invite token | A single-use token that a **member** makes so that a new **node** can join. It contains the address of the **member** that made it. |

## Objects and storage

| Term | Meaning |
|---|---|
| Object | An S3 object: its data, bucket, key and metadata. |
| Opaque ID | A random ID for an **object**. The **object**'s file has this name on disk and on **peers**, so the file name does not show the bucket or key. |
| Index | The SQLite table that maps bucket and key to **opaque ID** and holds **object** metadata. The names in it are encrypted. |
| Index record | The encrypted bucket, key and metadata of one **object**. Each **replica** has one. A new **node** uses them to make the **index** again. |

## Keys and encryption

| Term | Meaning |
|---|---|
| Passphrase | The **owner**'s secret. It is the login password. It is also the input to Argon2id, which gives the key that wraps the **master key**. |
| Master key | A random key for each **owner**. It wraps the **data keys**. A **passphrase** change or a rename does not change it. |
| Data key | A random key for each **object**. It encrypts the **object** data with XChaCha20-Poly1305. The **master key** wraps it. |
| Salt | A random value for Argon2id. It is stored in the **node record**. |
| Node record | The **node name**, **node ID**, **salt** and wrapped **master key** of a **node**. Every **member** holds every node record, so an **owner** can recover the **node** from any **peer**. |
| Key file | A local file with the unwrapped **master key**. Only the tytus user can read it. With it, the **node** can serve S3 after a reboot without a login. |

## Replication

| Term | Meaning |
|---|---|
| Replica | An encrypted copy of an **object** on a **peer**. **Peers** cannot read it. |
| Replication factor | The number of **peers** that hold a **replica** of each **object**. Each **node** sets it in its config file. |
| Rendezvous ranking | The order of **members** for one **object**. Each **node** computes it from a hash of the **opaque ID** and each **node ID**, so all **nodes** get the same order without a shared placement table. **Replicas** go to the first **members** in the order. |
| Re-replication | Copying **replicas** to the next **members** in the **rendezvous ranking** when a **peer** is offline for longer than a threshold. Any **node** that holds a **replica** can do the copy. |
| Reconcile | A periodic check where a **peer** compares its **replicas** with the **owner**'s **index** and deletes the **replicas** of deleted **objects**. |
