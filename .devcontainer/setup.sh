#!/usr/bin/env bash
# Installs what CI uses: the wasm32v1-none target, the Stellar CLI from
# .github/workflows/ci.yml and mdBook for the docs site.
set -euo pipefail

STELLAR_CLI_VERSION=30.0.1 # keep in step with stellar/stellar-cli@v... in ci.yml
MDBOOK_VERSION=0.5.4

case "$(uname -m)" in
  x86_64) arch=x86_64; mdbook_target=x86_64-unknown-linux-gnu ;;
  aarch64 | arm64) arch=aarch64; mdbook_target=aarch64-unknown-linux-musl ;;
  *) echo "unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac

rustup target add wasm32v1-none
rustup component add rustfmt clippy

bin="${CARGO_HOME:-$HOME/.cargo}/bin" # already on PATH
mkdir -p "$bin"
curl -fsSL "https://github.com/stellar/stellar-cli/releases/download/v${STELLAR_CLI_VERSION}/stellar-cli-${STELLAR_CLI_VERSION}-${arch}-unknown-linux-gnu.tar.gz" |
  tar -xz -C "$bin" stellar
curl -fsSL "https://github.com/rust-lang/mdBook/releases/download/v${MDBOOK_VERSION}/mdbook-v${MDBOOK_VERSION}-${mdbook_target}.tar.gz" |
  tar -xz -C "$bin" mdbook

stellar --version
mdbook --version
