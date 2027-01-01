# Contributing to Origin CLI

The [Rust library](origin-cli-rust/src/lib.rs) exports the registry client,
read API types and checksum verification. The [command handlers](origin-cli-rust/src/command.rs)
connect those operations to the `origin` executable.

## Build and Test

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

## Debugging in RustRover

Follow a library migration using temporary directories. The test leaves your installed library alone.

1. Open [origin-cli-rust](origin-cli-rust/) in RustRover. This directory contains the Cargo manifest and the pinned toolchain.
2. In [downloads.rs](origin-cli-rust/src/downloads.rs), find `copy_library` and set a breakpoint on `let mut count = 0;`.
3. Open **Run → Edit Configurations**, add a [Cargo configuration](https://www.jetbrains.com/help/rust/performing-tests.html) and set the working directory to `origin-cli-rust/`. Paste the following line into **Command**. RustRover supplies the `cargo` executable.

```text
test --locked --lib legacy_copy_retains_sources_and_is_retryable_without_publishing_corrupt_data
```

Choose **Debug** on that configuration. Inspect `previous` and `home`. They point to the temporary `previous` and `new` directories. Step into the loop to follow one revision from its receipt to the destination library.

## Pull Requests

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
