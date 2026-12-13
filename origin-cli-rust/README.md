# Origin CLI for Rust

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

## Browse and download

```sh
origin ls
origin ls --query smollm --limit 25
origin show smollm2-135m
origin download smollm2-135m
origin ps
origin ls --datasets
origin show iris --datasets
origin download iris --datasets
origin ps --datasets
```

Use `--revision ID` to select an immutable revision. The default is the first revision in the listing. Downloads go directly to the registry’s artifact URLs. The CLI installs a revision after every file passes its byte count and SHA-256 checks. `ps` inspects the local library offline.

`ORIGIN_ENDPOINT` overrides the default registry at `https://origin.transductive.io`. `--endpoint URL` takes precedence for one command. `--local` selects `http://localhost:8080`. `ORIGIN_HOME` or `--home PATH` selects the local library directory.

## Develop

Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` from `origin-cli-rust/`. The `origin_cli_rust` library exports the registry client, the read API types, and checksum verification.
