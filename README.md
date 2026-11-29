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

## Development

```bash
cd tytus-server && watchexec @.watchexec
cd tytus-ui && pnpm install && pnpm dev
```
