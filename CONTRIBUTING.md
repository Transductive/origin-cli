# Contributing to Origin CLI

The [Rust library](origin-cli-rust/src/lib.rs) exports the registry client,
read API types and checksum verification. The [command handlers](origin-cli-rust/src/command.rs)
connect those operations to the `origin` executable.

## Build and test

Install Git and [rustup](https://rustup.rs/). On Windows, install the Visual C++ Build Tools.
The [toolchain file](origin-cli-rust/rust-toolchain.toml) selects Rust, rustfmt and Clippy
when you run these commands from the crate directory.

```sh
cd origin-cli-rust
cargo build --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Tests use temporary libraries and a local registry fixture. Use synthetic data in
bug reports and redact personal paths and credentials. Report vulnerabilities
through the [private reporting process](SECURITY.md).

## Pull requests

Open a focused pull request against `main` and describe the change and the tests
you ran. Update the [CLI guide](origin-cli-rust/README.md) for changes to commands
or installation.

Resolve review conversations before squash merging. The [Rust checks](.github/workflows/ci.yml)
job requires Linux and Windows for code changes. Documentation-only changes skip
compilation. The project site has its own static checks. [@MarquisC](https://github.com/MarquisC)
reviews contributions as the repository code owner. Only @MarquisC can override
review or CI requirements on a pull request. All changes to `main` go through a
pull request, including maintainer changes.

Contributions are licensed under the [MIT License](LICENSE).
