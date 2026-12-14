# syntax=docker/dockerfile:1
FROM rust:1.100.1-slim-bookworm AS build
WORKDIR /src
COPY origin-cli-rust ./origin-cli-rust
WORKDIR /src/origin-cli-rust
FROM build AS check
RUN rustup component add rustfmt clippy
RUN cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked
FROM build AS windows
RUN apt-get update && apt-get install -y --no-install-recommends gcc-mingw-w64-x86-64 && rm -rf /var/lib/apt/lists/*
RUN rustup target add x86_64-pc-windows-gnu
RUN --mount=type=cache,id=origin-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=origin-cli-win-target,target=/src/origin-cli-rust/target \
    ORIGIN_CLI_BUILD_WITH_DOCKER=1 cargo build --locked --release --target x86_64-pc-windows-gnu --bin origin && \
    mkdir /out && cp target/x86_64-pc-windows-gnu/release/origin.exe /out/
FROM scratch AS public-windows-artifact
COPY --from=windows /out/origin.exe /origin.exe
