<!--
SPDX-FileCopyrightText: 2026 Kaio Cunha
SPDX-License-Identifier: MIT-0
-->

# tifo-template-rust

A Rust 2024 HTTP service starter for Tifo, built with Axum and Tokio. The template is public. Your GitHub credentials need permission to create the destination repository. For an existing Rust application, run Tifo from its clone with `--on-existing adopt`.

## Start a service

```sh
tifo app init --owner YOUR_ORG --name orders-api --template rust --dir ./orders-api
cd orders-api
```

## Run locally

Install [rustup](https://rustup.rs/). It uses the Rust, rustfmt, and Clippy versions in `rust-toolchain.toml`.

```sh
cargo run --locked
```

From a second terminal, run `curl --fail http://localhost:8080/healthz`. The response is `ok` followed by a newline. `GET /readyz` returns the same response while the service accepts traffic. It returns `503` and `not ready` from the stop signal until the server stops, so a load balancer stops sending requests before the drain.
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

## Security and releases

Run `./scripts/security repo` for secret detection and workflow checks. Run `./scripts/security image <image>` to scan a local image for fixed HIGH and CRITICAL vulnerabilities. The Security workflow runs the repository checks on each pull request and adds the image scan on `main`, every week, and on demand. Dependabot proposes weekly reviewed updates. `rust-toolchain.toml` pins Rust 1.100.1, so Dependabot updates the `rust` image only by digest or patch.

A valid `vMAJOR.MINOR.PATCH` tag on the default branch's history triggers a release in a generated repository. It runs the checks, scans the image, and publishes the OCI artifact to GHCR with both release and commit tags, SBOM, provenance, and a digest. Publishing requires that repository's Actions token to have permission to write packages. Deployment is separate. The template repository itself does not publish images.
