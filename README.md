# Origin CLI

Origin CLI is the command-line client for [Origin](https://origin.transductive.io/),
an open registry of models and datasets. We built it to make open LLMs
easier to study and use.

You can find a model, inspect its revisions and download the one you need
from your terminal. The CLI checks each file's size and SHA-256 digest
before adding the revision to your local library.

## Registry and Library

Search the registry for SmolLM, inspect a result and check your local
library without downloading any model files.

```sh
origin ls --query smollm
origin show smollm2-135m
origin ps
```

`origin ps` works offline. To inspect a dataset, try `origin show iris --datasets`.
Use `origin ps --datasets` to list the datasets you have installed.

To reproduce an experiment, record the revision ID and pass it to
`origin download` with `--revision ID`. Without that option, the CLI uses
the first revision in the listing.

## Guide

1. [Install the CLI](origin-cli-rust/README.md#install) or [upgrade an existing copy](origin-cli-rust/README.md#upgrade).
2. [Browse and download](origin-cli-rust/README.md#browse-and-download) from the public registry or another endpoint.
3. [Manage the local library](origin-cli-rust/README.md#local-library), change its location or migrate earlier downloads.

[Transductive OSS](https://transductive.github.io/) · [Project site](https://transductive.github.io/origin-cli/) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT license](LICENSE)
