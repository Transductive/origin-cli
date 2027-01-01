# Origin CLI

Origin CLI downloads models and datasets from the [Origin registry](https://origin.transductive.io)
into a local library. A script can request a specific revision to use the
same files across machines, even after a newer revision is published.

## Registry and Library

`origin ls` lists what the registry offers. `origin ps` lists what you have
installed and works offline. The following commands inspect a dataset and
then check the local library without downloading any files.

```sh
origin show iris --datasets
origin ps --datasets
```

Use `origin download` with `--revision ID` to select a revision. The default
is the first revision in the listing. Before installing it, the CLI checks
each file against its expected byte count and SHA-256 digest.

## Guide

1. [Install the CLI](origin-cli-rust/README.md#install) or [upgrade an existing copy](origin-cli-rust/README.md#upgrade).
2. [Browse and download](origin-cli-rust/README.md#browse-and-download) from the public registry or another endpoint.
3. [Manage the local library](origin-cli-rust/README.md#local-library), change its location or migrate earlier downloads.

[Project site](https://transductive.github.io/origin-cli/) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE)
