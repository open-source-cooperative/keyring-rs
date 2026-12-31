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
cargo run --all-features --example keyring-cli -- info || exit 1
echo "Build all-features examples"
cargo build --all-features --example unit-test || exit 1
echo "Build autoselect examples"
cargo build --example autoselect --example set-or-clear-three || exit 1
echo "Rust doc"
env RUSTDOCFLAGS="-D warnings -D missing_docs" cargo doc --no-deps || exit 1
