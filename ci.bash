#!/usr/bin/env bash
#
# run the same code as the ci.yml workflow
#
echo "Format check"
cargo fmt --check || exit 1
echo "Clippy check"
cargo clippy --no-deps --all-targets --all-features -- -D warnings || exit 1
echo "MSRV Clippy check"
cargo +1.89 clippy --no-deps --all-targets --all-features -- -D warnings || exit 1
echo "Build and test lib"
cargo test --lib --all-features || exit 1
echo "Build and run cli"
cargo run --features all_stores --example keyring-cli -- info || exit 1
echo "Build and run cli with autoselect"
cargo run --features all_stores,autoselect --example keyring-cli -- info || exit 1
echo "Build all_stores examples"
cargo build --features all_stores --example unit-test || exit 1
echo "Build autoselect examples"
cargo build --features autoselect --example autoselect --example set-or-clear-three || exit 1
echo "Rust doc"
cargo doc --no-deps --all-features || exit 1
