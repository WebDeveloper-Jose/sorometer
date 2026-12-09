# Install

## Requirements

| Tool | Needed for |
|---|---|
| [Rust](https://rustup.rs) 1.91 or newer | Building sorometer |
| [Stellar CLI](https://developers.stellar.org/docs/tools/cli) and the `wasm32v1-none` target | Building the contract WASM you profile |

sorometer itself never talks to a network.

## Install the CLI

### Download a release

Each [GitHub release](https://github.com/sorocon-labs/sorometer/releases) has an archive for every platform below and a `SHA256SUMS` file covering them:

| Platform | Archive |
|---|---|
| Linux x86_64 | `sorometer-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux arm64 | `sorometer-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS, Apple silicon | `sorometer-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `sorometer-<version>-x86_64-apple-darwin.tar.gz` |
| Windows x86_64 | `sorometer-<version>-x86_64-pc-windows-msvc.zip` |

```bash
grep x86_64-unknown-linux-gnu SHA256SUMS | sha256sum --check
tar -xzf sorometer-<version>-x86_64-unknown-linux-gnu.tar.gz
./sorometer-<version>-x86_64-unknown-linux-gnu/sorometer --version
```

Put the `sorometer` binary on your `PATH`. On macOS, check with `shasum -a 256 --check` instead of `sha256sum --check`.

### Build from source

```bash
cargo install --locked --git https://github.com/sorocon-labs/sorometer sorometer-cli
sorometer --version
```

The first build compiles the Soroban host and takes a few minutes.

`sorometer --version` also names the soroban-sdk it was built with, for example `sorometer 0.1.0 (soroban-sdk 30.0.0)`. Its host and Mainnet snapshot are what every measurement uses, so two builds with different SDKs can report different numbers for the same call.

## Profile your contract

```bash
cd my-contract
stellar contract build
sorometer init
```

Edit `sorometer.toml`: point the `[[contracts]]` entry at your WASM (for example `target/wasm32v1-none/release/my_contract.wasm`) and list the calls to measure. Then:

```bash
sorometer run
```

## Keep a baseline

```bash
sorometer run -o sorometer-report.json     # on main, commit or upload the file
sorometer run --baseline sorometer-report.json
```

The second command exits with 1 when any metric of any call grew more than `--tolerance` percent (5 by default).

## Try the examples in this repository

```bash
git clone https://github.com/sorocon-labs/sorometer
cd sorometer
rustup target add wasm32v1-none
(cd examples && stellar contract build)
cargo run -p sorometer-cli -- run -c examples/sorometer.toml --budget examples/budget.toml
```

Next: [configuration](configuration.md), or [troubleshooting](troubleshooting.md) if something fails.
