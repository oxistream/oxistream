# Upgrades and backups

## Upgrades

Versions follow [semantic versioning](https://semver.org). Minor and patch releases are compatible; a new major version may contain breaking changes to configuration, the API (`/api/v1`) or behaviour. [GitHub Releases](https://github.com/oxistream/oxistream/releases) lists the changes of each release.

1. Read the release notes, especially before a new major version.
2. Back up the database (see below).
3. Bump the image tag (or the chart version) and deploy. Migrations from `backend/migrations` run at startup, before the server listens. With several replicas, the first one to start applies them. The others wait on sqlx's migration lock.

!!! warning "No downgrades"

    Migrations only go forward. To go back, restore the backup taken before the upgrade.

Installation-specific steps are in [Docker](../setup/docker.md#upgrade), [Compose](../setup/compose.md#upgrade) and [Kubernetes](../setup/kubernetes.md).

## Backups

All state lives in PostgreSQL. That covers users, sessions, settings, subscriptions, groups, playlists, likes, history, blocked channels and hidden videos, watch parties and the video metadata cache.

`/var/lib/oxistream` only holds RustyPipe's cache and does not need a backup.

```sh
pg_dump -Fc -d "$OXISTREAM_DATABASE_URL" > oxistream-$(date +%F).dump
pg_restore --clean --if-exists -d "$OXISTREAM_DATABASE_URL" oxistream-YYYY-MM-DD.dump
```

Restore into the same or a newer PostgreSQL major version, with the server stopped. For Compose, see [Compose backups](../setup/compose.md#backups). On CloudNativePG, use its backup support (Barman or volume snapshots).

