# Origin CLI

Our work on Origin explores how researchers can share the exact models and
datasets used in an experiment. Repeating a run on another machine requires
knowing which revisions were used and verifying that the files match.

Origin CLI retrieves specific revisions from the [Origin registry](https://origin.transductive.io).
It checks each file against its expected byte count and SHA-256 digest before
installing the revision in a local library.

## Registry and Library

`origin ls` lists what the registry offers. `origin ps` lists what you have
installed and works offline. The following commands inspect a dataset and
then check the local library without downloading any files.

```sh
origin show iris --datasets
origin ps --datasets
```

Record the revision ID alongside the experiment. Pass it to `origin download`
with `--revision ID` to retrieve the same inputs later. Without that option,
the CLI uses the first revision in the listing.

## Guide

1. [Install the CLI](origin-cli-rust/README.md#install) or [upgrade an existing copy](origin-cli-rust/README.md#upgrade).
2. [Browse and download](origin-cli-rust/README.md#browse-and-download) from the public registry or another endpoint.
3. [Manage the local library](origin-cli-rust/README.md#local-library), change its location or migrate earlier downloads.

[Transductive OSS](https://transductive.github.io/) · [Project site](https://transductive.github.io/origin-cli/) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE)
