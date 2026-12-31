## Keyring-rs

[![build](https://github.com/open-source-cooperative/keyring-rs/actions/workflows/ci.yaml/badge.svg)](https://github.com/open-source-cooperative/keyring-rs/actions) [![codecov](https://codecov.io/gh/open-source-cooperative/keyring-rs/graph/badge.svg)](https://codecov.io/gh/open-source-cooperative/keyring-rs)
[![dependencies](https://deps.rs/repo/github/open-source-cooperative/keyring-rs/status.svg)](https://deps.rs/repo/github/open-source-cooperative/keyring-rs)
[![crates.io](https://img.shields.io/crates/v/keyring.svg)](https://crates.io/crates/keyring)
[![docs.rs](https://img.shields.io/docsrs/keyring/latest)](https://docs.rs/keyring)

This crate provides client applications with easy access to the [Rust keyring ecosystem](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring). Complete documentation may be found [in this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate).

## Usage

Detailed usage information—well worth your time—may be found in [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate). The super-short version is:

- Specify this crate as a dependency.

- Specify features corresponding to the specific credential stores you want to use.

- If you want `Entry::new` to auto-select a default credential store for you, then do
  ```rust
  use keyring::AutoEntry as Entry;
  ```

  Two examples of this approach are in the `autoselect` source directory.

- If you want to control the default credential store yourself, just `use keyring::Entry` as usual, and either call `use_preferred_store_as_default` (if you want the crate to pick an appropriate store) or `use_known_store_as_default` (if you want to specify the store).

## Features

This crate has many features, none of which are selected by default. Each feature selects a particular credential store to include in the build. Pick the stores you want to be available for use at runtime. (If you want them all available, specify `--all-features`.) Complete documentation of the features may be found in [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate).

## Examples

This crate has many examples. Reading them can help you get started using the crate, and you are free to use code from any of the examples in your application. Complete descriptions can be found in [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate).

## Upgrading from prior versions

Clients who relied on the behavior of prior versions to select their default credential store automagically just need to specify features for their desired stores and then use `AutoEntry` as described above in the [usage section](#usage).  See [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate) for complete details and instructions. 

Clients who were using the `cli` feature in version 4 (which has gone away) can either specify specific features (for the stores they want to use) or they can build with  `--all-features` (which loads all the stores). See [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate) for complete details and instructions.

## Credential Stores Wanted!

If you are a credential store module developer, you are strongly encouraged to contribute a connector for your module (and an associated feature) to this crate, thus making it available to users (in the test apps) and application developers (via sample code). See [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate) for complete details and instructions.

## History

This crate has a long history. It was first written by [Walther Chen](https://github.com/hwchen) as an "API library plus credential store" combination. Currently maintained by [Dan Brotsky](https://github.com/brotskydotcom) and [Luca Cappelletti](https://github.com/LucaCappelletti94), it can still be used in the original way, but the library/API parts have been moved into the [keyring-core crate](https://crates.io/crates/keyring-core) and the credential stores into [separate crates](https://crates.io/search?q=keyring%20credential%20store) of their own. This allows developers of keyring-using applications a lot more control over exactly what credential stores to use on which platforms. The [Contributors file](Contributors.md) lists the many, many people who have contributed to various generations of this crate.

## License

Licensed under either of

* [Apache License, Version 2.0](http://www.apache.org/licenses/LICENSE-2.0)
* [MIT license](http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
