# Docker Compose

Runs the released image `ghcr.io/oxistream/oxistream:1` with PostgreSQL 18, on `127.0.0.1:8080` by default. Set `OXISTREAM_IMAGE` in `.env` to pin a version.

```sh
cp .env.example .env
# Set POSTGRES_PASSWORD (openssl rand -hex 32) and
# OXISTREAM_PROXY_SECRET (openssl rand -base64 48) in .env.
docker compose up -d
```

Setup, upgrades and backups: [docs/setup/compose.md](../../docs/setup/compose.md). Variables: [docs/configuration.md](../../docs/configuration.md). TLS and reverse proxies: [docs/advanced/reverse-proxy.md](../../docs/advanced/reverse-proxy.md).
