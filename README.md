<!--
SPDX-FileCopyrightText: 2026 Kaio Cunha
SPDX-License-Identifier: MIT-0
-->

# tifo-template-rust

A Rust 2024 HTTP service starter for Tifo, built with Axum and Tokio. Use GitHub's **Use this template** to copy it into a new repository.

## Run locally

Install [rustup](https://rustup.rs/). It uses the Rust, rustfmt, and Clippy versions in `rust-toolchain.toml`.

```sh
cargo run --locked
```

From a second terminal, run `curl --fail http://localhost:8080/healthz`. The response is `ok` followed by a newline.
Use `PORT=9000 cargo run --locked` to change the port. The server listens on all interfaces, logs lifecycle events as JSON, and shuts down gracefully on SIGINT or SIGTERM on Unix.

## Run the checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo install --locked cargo-audit --version 0.23.0
cargo audit
```

## Build and run the container

```sh
docker build -t tifo-template-rust .
docker run --rm -p 127.0.0.1:8080:8080 tifo-template-rust
```

Run `bash scripts/smoke-container.sh` with Docker, curl, and jq. It checks the health endpoint on a custom port, verifies the container user, and sends SIGTERM and SIGINT.

## Add a route

Add an Axum handler and register it in `app()` in `src/main.rs`. Add a route test in `src/tests.rs`.

## License

The starter files use [MIT-0](LICENSES/MIT-0.txt). Choose a license for the code you add.
