#!/usr/bin/env bash
#
# run the same code as the ci.yml workflow
#
echo "Format check"
cargo fmt --check || exit 1
echo "Clippy check"
cargo clippy --no-deps --all-targets --all-features -- -D warnings || exit 1
echo "MSRV Clippy check"
cargo +1.88 clippy --no-deps --all-targets --all-features -- -D warnings || exit 1
echo "Build and test lib"
cargo test --lib --all-features || exit 1
echo "Build and run cli"
cargo run --features all_stores --example keyring-cli -- info || exit 1
echo "Build and run cli with legacy"
cargo run --features all_stores,legacy --example keyring-cli -- info || exit 1
echo "Build all_stores examples"
cargo build --features all_stores --example unit-test || exit 1
echo "Build legacy examples"
cargo build --features legacy --example legacy --example set-or-clear-three || exit 1
echo "Rust doc"
cargo doc --no-deps --all-features || exit 1
