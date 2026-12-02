# tytus

[![CI](https://github.com/PUT-CS/tytus/actions/workflows/ci.yml/badge.svg)](https://github.com/PUT-CS/tytus/actions/workflows/ci.yml)

Self-hosted backup storage replicated across a group of peers.

## Features

- S3 compatible
- Fully encrypted storage
- Configurable replication factor
- Read from any node holding a replica
- Nodes can join at any time
- Web UI

## Configuration

The node reads a TOML file from the path in `TYTUS_CONFIG`. The default path is `./tytus.toml`. If the file does not exist, the node writes a default config there. [`tytus.example.toml`](tytus.example.toml) shows all keys.

| Key | Default | Description |
| --- | --- | --- |
| `listen` | `"0.0.0.0:1923"` | Address and port for the S3 API and web UI |
| `database` | `"tytus.db"` | Path to the SQLite database |

## Docker

The image contains the server and the web UI. The UI is at `http://localhost:1923/ui/`.

```bash
docker build -t tytus .
docker run -p 1923:1923 -v tytus-data:/data tytus
```

The node keeps its config and data in `/data`. [`docker-compose.example.yml`](docker-compose.example.yml) shows a single node.

Released images are on GHCR for `linux/amd64`:

```bash
docker pull ghcr.io/put-cs/tytus:latest
```

## Development

```bash
docker compose up
```

This starts one node on port 1923 and the UI on http://localhost:4000/ui/. Both reload when their source changes. To also start nodes on ports 1924 and 1925:

```bash
docker compose --profile multi up
```

The first start builds the dev images and the server, so it takes a few minutes. Named volumes keep the build caches and the data of each node.
