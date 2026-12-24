## Keyring-rs

[![build](https://github.com/open-source-cooperative/keyring-rs/actions/workflows/ci.yaml/badge.svg)](https://github.com/open-source-cooperative/keyring-rs/actions) [![codecov](https://codecov.io/gh/open-source-cooperative/keyring-rs/graph/badge.svg)](https://codecov.io/gh/open-source-cooperative/keyring-rs)
[![dependencies](https://deps.rs/repo/github/open-source-cooperative/keyring-rs/status.svg)](https://deps.rs/repo/github/open-source-cooperative/keyring-rs)
[![crates.io](https://img.shields.io/crates/v/keyring.svg)](https://crates.io/crates/keyring)
[![docs.rs](https://docs.rs/keyring/badge.svg)](https://docs.rs/keyring)

This crate provides client applications with easy access to the [Rust keyring ecosystem](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring).

## Usage

Detailed usage information—well worth your time—may be found in [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate). The super-short version is:

- Specify this crate as a dependency.
- Either specify the `autoselect` feature by itself, or specify features corresponding to the specific credential stores you want to use.
- If you specify the `autoselect` feature, write your code as in the `autoselect` or `set-or-clear-three` examples (which assume the default credential store is already chosen).
- If you specify specific credential store features, write your code as in the `unit-test` or `keyring-cli` examples (which choose the default credential store at startup).

## Features

This crate has many features, none of which are selected by default. Complete documentation of these features may be found in [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate). The super-short version is:

- The `autoselect` feature automatically selects and instantiates a credential store for you. It only works on Mac, Win, and *nix variants where you can access the Secret Service, or in Flatpak apps via the Secret portal.
- The `all_stores` feature makes every credential store available. You will have to pick the one you want to use as the default.
- All the other features enable specific credential stores. Pick the ones you want available, and then select one at runtime to use as the default.

## Upgrading from prior versions

Clients who relied on the (default) behavior of prior versions to select their default credential store automagically will now have to specify the `autoselect` feature explicitly in their `keyring` dependency. (This includes clients who specified the `v1` feature explicitly; that feature is now called `autoselect`.)

Clients who were using the `cli` feature in version 4 should change that feature to be called `all_stores` or (better) explicitly specify the credential store features they want. These clients will have to update the code they use to load those credential stores, as the names and structure of the instantiation code has changed. See [this document](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring-Crate) for complete details and instructions.

## History

This crate has a long history. It was first written by [Walther Chen](https://github.com/hwchen) as an "API library plus credential store" combination. Currently maintained by [Dan Brotsky](https://github.com/brotskydotcom), it can still be used in the original way, but the library/API parts have been moved into the [keyring-core crate](https://crates.io/crates/keyring-core) and the credential stores all in [separate crates](https://crates.io/search?q=keyring%20credential%20store) of their own. This allows developers of keyring-using applications a lot more control over exactly what credential stores to use on which platforms. The [Contributors file](Contributors.md) lists the many, many people who have contributed to various generations of this crate.

## Demonstration Applications

### Rust CLI

The `keyring-cli` binary produced by building the `keyring-cli` example app in this crate is a command-line interface for issuing one keyring call at a time and examining its results. Issue the command
```shell
keyring-cli --help
```
for usage information.

### Python Module

The CLI provided by this crate is neither efficient nor convenient for scripting, because each invocation loads a credential store, issues just one command against it, and then outputs the results in a format that is hard to parse. If you are looking to do scripting of keyring commands, you are better off using the Python wrapper for this crate available on PyPI in the [rust-native-keyring project](https://pypi.org/project/rust-native-keyring/). Use the shell command
```shell
pip install rust-native-keyring
```
to install it and
```python
import rust_native_keyring
```
to load it into your Python REPL. The sources for this Python module are built using [PyO3](https://github.com/PyO3/pyo3) and can be found in [this repository](https://github.com/open-source-cooperative/keyring-for-python).

### Cross-platform GUI

There is a [Tauri 2.0](https://tauri.app/) cross-platform GUI for Keyring in [this repository](https://github.com/open-source-cooperative/keyring-demo). This GUI allows you to poke around in any of the keyring-compatible credential stores available on your platform. This GUI is currently in public beta testing on iOS, macOS, and Android (instructions [here for iOS/macOS](https://github.com/open-source-cooperative/keyring-demo/issues/2) and [here for Android](https://github.com/open-source-cooperative/keyring-demo/issues/1)), and it’s available for MacOS (not sandboxed), Linux, and Windows on [CrabNebula](https://web.crabnebula.cloud/brotskydotcom/keyring-demo/releases).

## Example Applications

In addition to the `keyring-cli` and `autoselect` examples mentioned above, there are some other useful example applications in this crate.

### Unit Test

This app, which is available on all platforms that can run command-line apps, will run unit tests against all the credential stores available on that platform. Developers that contribute credential store modules to this crate (see [below](#credential-stores-wanted)) should be sure to run these unit tests against their store once they’ve integrated it.

### Leak Test

This is another example that developers should use to test their credential store implementations. It makes sure that none of the secret data that is being transferred to and from the credential store leaks into the heap via dropped data. Read the shell scripts for info about how to use it, and try it with the `keyring-core::sample` store to see what it looks like when secrets do leak.

### Set or Clear Three

Mac, Win, and \*nix provide native viewers for seeing the credentials in their native stores. The little `set-or-clear-three` example creates or deletes three sample applications using the keyring. Users can then look at the native viewers to see how those credentials appear (and disappear) in the platform viewers, and how they can be manipulated by those viewers. This is a great way to understand how the conventions used by the keyring compare to those used by other tools. Invoke it with no arguments to get usage information.

## Credential Stores Wanted!

If you are a credential store module developer, you are strongly encouraged to contribute a connector for your module to this crate, thus making it available to users (in the test apps) and application developers (via sample code). See the docs for the `store` module for details.

## License

Licensed under either of

* [Apache License, Version 2.0](http://www.apache.org/licenses/LICENSE-2.0)
* [MIT license](http://opensource.org/licenses/MIT)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
