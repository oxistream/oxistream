# Oxistream Helm chart

Deploys Oxistream on Kubernetes 1.29+ with Helm 3 or 4. PostgreSQL 18 or newer is required and not part of the chart. Replace `X.Y.Z` with a version from [GitHub Releases](https://github.com/oxistream/oxistream/releases); the image tag defaults to the chart's `appVersion`. In the repository, the chart is versioned `0.0.0` (releases set the real version), so set `image.tag` when installing from a checkout.

```sh
helm install oxistream oci://ghcr.io/oxistream/charts/oxistream --version X.Y.Z \
  --set database.url='postgres://oxistream:secret@postgres:5432/oxistream' \
  --set config.OXISTREAM_PUBLIC_URL=https://oxistream.example.com
```

Installation, CloudNativePG, all values, ingress and multiple replicas: [docs/setup/kubernetes.md](../../../docs/setup/kubernetes.md). Variables for `config`: [docs/configuration.md](../../../docs/configuration.md). Every value is also commented in [`values.yaml`](values.yaml).
