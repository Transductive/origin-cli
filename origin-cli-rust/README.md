# Using Origin CLI

This guide uses `origin` for both models and datasets. Commands select models
by default. Add `--datasets` to work with datasets.

## Install

Install Git and Rust with Cargo. Native Windows builds also use the Visual C++ Build Tools.

```sh
git clone https://github.com/Transductive/origin-cli.git
cd origin-cli
cargo install --locked --path origin-cli-rust
origin --version
```

The source installers use a sparse checkout and add Cargo’s bin directory to your path when needed.

```bash
curl -fsSL https://raw.githubusercontent.com/Transductive/origin-cli/main/origin-cli-rust/install.sh | bash
```

```powershell
(Invoke-RestMethod 'https://raw.githubusercontent.com/Transductive/origin-cli/main/origin-cli-rust/install.ps1') | Invoke-Expression
```

Set `ORIGIN_SOURCE_REF` to select a branch or tag. On Windows, set `ORIGIN_INSTALL_WITH_DOCKER=1` to build the executable with Docker Desktop’s Linux containers.

## Browse and Download

```sh
origin ls
origin ls --query smollm --limit 25
origin show smollm2-135m
origin download smollm2-135m
origin ps
```

The same sequence for a dataset uses `--datasets` on each command.

```sh
origin ls --datasets
origin show iris --datasets
origin download iris --datasets
origin ps --datasets
```

Use `--revision ID` to select an immutable revision. The default is the first revision in the listing. Downloads go directly to the registry’s artifact URLs. The CLI installs a revision after every file passes its byte count and SHA-256 checks. `ps` inspects the local library offline.

The CLI reports new artifact download attempts to the selected registry for approximate download counts. If reporting is unavailable, file transfers and checksum verification continue. Reusing a verified local revision does not create another download attempt.

## Registry Endpoints

`ORIGIN_ENDPOINT` overrides the default registry at `https://origin.transductive.io`. `--endpoint URL` takes precedence for one command. `--local` selects `http://localhost:8080`.

## Local Library

The default library is `Origin Library` in your home directory. To see your downloads in Origin’s browser UI, use **Link Origin Library** in Inference and select its `models` folder. `ORIGIN_HOME` or `--home PATH` selects a different library.

Run `origin migrate-library` to copy and verify installed revisions from the previous default library, such as `%LOCALAPPDATA%\Origin` on Windows. It works offline and leaves the originals in place. Running it again reuses matching revisions. To keep using the original library from the terminal, point `--home` at it explicitly.

## Upgrade

Run `origin upgrade` to build the current `main` of this repository with the locked dependencies and replace the executable at its existing path. A Windows CLI built with the Docker installer uses Docker again. You can also select Docker with `origin upgrade --docker`. The command checks the staged executable’s version before replacing the installed copy. If your installed CLI predates the `upgrade` command, run the source installer once first.

[Overview](../README.md) · [Developer setup](../CONTRIBUTING.md#build-and-test)
