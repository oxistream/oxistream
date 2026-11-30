# Releasing

Releases are automatic. Every push to `main` whose CI run succeeds goes through [semantic-release](https://semantic-release.gitbook.io/), which reads the [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) since the last tag, picks the next version, tags it and publishes the release. Nobody bumps versions by hand.

The changelog is the list of [GitHub Releases](https://github.com/oxistream/oxistream/releases). There is no `CHANGELOG.md`.

## Commit types and versions

| Commits since the last release | Next version |
| --- | --- |
| A breaking change (`type(scope)!:` or a `BREAKING CHANGE:` footer) | major, `1.4.2` → `2.0.0` |
| `feat` | minor, `1.4.2` → `1.5.0` |
| `fix`, `perf` | patch, `1.4.2` → `1.4.3` |
| only `docs`, `style`, `refactor`, `test`, `build`, `ci`, `chore` | no release |

The highest bump wins. Commits without a release wait for the next one that has it; this includes dependency updates (`build(deps)`). The first release is `v1.0.0`.

Release notes group features, bug fixes and performance changes, each line with its scope, and list breaking changes first. Since every commit lands on `main` as is (rebase and merge), commit subjects are the release notes: write them for users.

## What counts as a breaking change

A change is breaking when an existing deployment or client can stop working after the upgrade:

- An `OXISTREAM_*` variable is renamed or removed, changes its meaning or default in a way that changes behaviour, or becomes required.
- An upgrade needs a manual step, or a migration cannot simply run forward on existing data.
- A Helm value is renamed or removed.
- A YouTube-style route (`/watch?v=`, `/channel/…`, `/@handle`, `/playlist?list=`, `/results?search_query=`, `/shorts/…`, `/{videoId}`) changes.
- Something under `/api/v1` is removed or renamed, or changes its type or meaning. New endpoints and fields are not breaking.

Never breaking:

- UI-only changes, however large.
- Fixes for YouTube extraction (clients, deobfuscation, parsing). They are plain `fix` commits.

Mark a breaking change with `!` and explain the upgrade in the footer:

```text
feat(auth)!: require an admin group when local accounts are off

BREAKING CHANGE: with OXISTREAM_AUTH_LOCAL_ENABLED=false, set
OXISTREAM_OIDC_ADMIN_GROUP, or the server does not start.
```

## Versions in the repository

The repository version stays `0.0.0`: the workspace version in `backend/Cargo.toml` and `version` and `appVersion` in `deploy/helm/oxistream/Chart.yaml`. Nothing commits back to `main`. The release workflow injects the real version:

- The server binary reads `OXISTREAM_VERSION` at compile time (the `VERSION` build argument of the `Dockerfile`). The admin status page, the instance endpoint and the OpenAPI document show it. Builds without it report `0.0.0`.
- The image gets it as `org.opencontainers.image.version` and in its tags.
- The chart is packaged with `helm package --version --app-version`.

## The workflow

`.github/workflows/release.yml` starts when the `CI` workflow completes for a push to `main`, and only if it succeeded. A tag pushed with the workflow's own token starts no other workflows, so one run does everything:

1. `release`: semantic-release (configured in `.github/release/`) computes the version from the commit CI tested. If `main` has moved on in the meantime, it skips; the CI run of the newer commit releases both. Otherwise it pushes the tag `vX.Y.Z` and creates the GitHub release with the notes.
2. `image`: builds the image for `linux/amd64` and `linux/arm64` with the version and commit as build arguments, pushes it to `ghcr.io/OWNER/oxistream` with SBOM and provenance attestations, and attests the build provenance.
3. `chart`: packages the Helm chart with the version and pushes it to `oci://ghcr.io/OWNER/charts/oxistream`.

Without a release-worthy commit, only the first job runs.

## Tags

| Tag | Example for `v1.2.3` |
| --- | --- |
| `X.Y.Z` | `1.2.3` |
| `X.Y` | `1.2` |
| `X` | `1` |
| `latest` | not for pre-releases |
| `sha-<short commit>` | `sha-1a2b3c4` |

Pre-release versions such as `1.2.0-rc.1` would not move `latest`; semantic-release only releases from `main`, so there are none today.

## Dry runs

Run the `Release` workflow manually ("Run workflow") on `main`. It runs `semantic-release --dry-run` with a read-only token and prints the next version and its release notes, without tagging or publishing. Check "Also build" to build the image and package the chart of that version as well; nothing is pushed.

Locally, from a clone with `main` checked out (Node 26.13 or later):

```sh
cd .github/release
npm ci --ignore-scripts
npx semantic-release --dry-run --no-ci
```

Outside GitHub Actions the GitHub plugin is left out, so no token is needed. Without push access the run warns that it could not push, which is expected.

## First release

New GHCR packages start private. After the first release, make the image and the chart package public in the package settings.
