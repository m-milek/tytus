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

## Development

```bash
cd tytus-server && watchexec @.watchexec
cd tytus-ui && pnpm install && pnpm dev
```
