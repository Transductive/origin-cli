# Origin CLI

`origin` is a command-line client for the [Origin registry](https://origin.transductive.io).
It lists models and datasets, shows their revisions and downloads files into
a local library. A revision is installed only after every file matches its
expected byte count and SHA-256 digest.

## Registry and library

`origin ls` lists what the registry offers. `origin ps` lists what you have
installed and works offline. The following commands inspect a dataset and
then check the local library without downloading any files.

```sh
origin show iris --datasets
origin ps --datasets
```

For a reproducible download, select the revision explicitly with
`--revision ID`. Otherwise the CLI uses the first revision in the listing.

## Guide

1. [Install the CLI](origin-cli-rust/README.md#install) or [upgrade an existing copy](origin-cli-rust/README.md#upgrade).
2. [Browse and download](origin-cli-rust/README.md#browse-and-download) from the public registry or another endpoint.
3. [Manage the local library](origin-cli-rust/README.md#local-library), change its location or migrate earlier downloads.

[Project site](https://transductive.github.io/origin-cli/) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE)
