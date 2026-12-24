#![doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))]

use std::collections::HashMap;
use std::sync::Arc;

pub use keyring_core::{
    CredentialStore, Error, Result, add_named_store, drop_named_store, get_default_store,
    get_named_store, set_default_store, unset_default_store,
};

#[cfg(feature = "autoselect")]
pub mod autoselect;
#[cfg(feature = "autoselect")]
pub use autoselect::Entry;
#[cfg(not(feature = "autoselect"))]
pub use keyring_core::Entry;

#[cfg(all(feature = "portal", target_os = "linux"))]
mod portal;
pub mod stores;
pub use stores::*;

/// An alphabetic list of the credential store names you can load.
pub const KNOWN_STORES: [&str; 10] = [
    "android",
    "dsecret",
    "keychain",
    "keyutils",
    "portal",
    "protected",
    "sample",
    "turso",
    "windows",
    "zsecret",
];

/// Load one of the known stores and make it the default store.
///
/// No modifiers are passed to the store builder.
///
/// Gives an `Invalid` error if the store name is not known.
///
/// Any errors from store creation are propagated.
pub fn use_known_store_as_default(known_store: &str) -> Result<()> {
    let store = load_known_store_with_configuration(known_store, &HashMap::new())?;
    set_default_store(store);
    Ok(())
}

/// Load one of the known stores and make it the default store.
///
/// No modifiers are passed to the store builder, except in the case of the sample store,
/// in which case persistence to the default location is turned on.
///
/// Gives an `Invalid` error if the store name is not known.
///
/// Any errors from store creation are propagated.
pub fn use_known_store_with_configuration_as_default(
    known_store: &str,
    config: &HashMap<&str, &str>,
) -> Result<()> {
    let store = load_known_store_with_configuration(known_store, config)?;
    set_default_store(store);
    Ok(())
}

/// Instantiates an appropriate "platform-native" store and makes it the default store.
///
/// Relies on [get_preferred_store_name] to select the appropriate store.
///
/// If no platform-appropriate store is available, this will return a
/// [NotSupportedByStore](Error::NotSupportedByStore) error.
pub fn use_preferred_store_as_default() -> Result<()> {
    use_preferred_store_with_configuration_as_default(&HashMap::new())
}

/// Instantiates an appropriate "platform-native" store, passing the supplied
/// configuration, and makes it the default store.
///
/// Relies on [get_preferred_store_name] to select the appropriate store.
///
/// If no platform-appropriate store is available, this will return a
/// [NotSupportedByStore](Error::NotSupportedByStore) error.
pub fn use_preferred_store_with_configuration_as_default(
    config: &HashMap<&str, &str>,
) -> Result<()> {
    let known_store = get_preferred_store_name()?;
    use_known_store_with_configuration_as_default(known_store, config)
}

/// Return the name of the "most preferred" known store whose feature is enabled.
///
/// Here is a summary of the preference order, which always prefers the platform-specific
/// stores to the cross-platform stores. Read the code for the complete logic.
///
/// * On macOS and iOS, preference order is `keychain`, then `protected`.
/// * On iOS, the preferred store is `protected`.
/// * On Android, the preferred store is `android`.
/// * On Windows, the preferred store is `windows`.
/// * On bare Linux, preference order is `keyutils`, then `zsecret`, then `dsecret`.
/// * On Flatpak Linux where the Flatpak settings allow access to Secret Service
///   via the dbus, preference order is `zsecret` then `dsecret`.
/// * On Flatpak Linux with no access to Secret Service, the preferred store is `portal`.
/// * On other *nix operating systems, preference order is `zsecret` then `dsecret`.
/// * On all platforms, if none of the platform-specific stores are enabled, then
///   the preference order is `file` followed by `turso`.
///
/// If no platform-appropriate store is available, this will return a
/// [NotSupportedByStore](Error::NotSupportedByStore) error.
pub fn get_preferred_store_name() -> Result<&'static str> {
    let name = if cfg!(target_os = "macos") {
        if cfg!(feature = "keychain") {
            "keychain"
        } else if cfg!(feature = "protected") {
            "protected"
        } else {
            ""
        }
    } else if cfg!(target_os = "ios") {
        if cfg!(feature = "protected") {
            "protected"
        } else {
            ""
        }
    } else if cfg!(target_os = "android") {
        if cfg!(feature = "android") {
            "android"
        } else {
            ""
        }
    } else if cfg!(target_os = "windows") {
        if cfg!(feature = "windows") {
            "windows"
        } else {
            ""
        }
    } else if cfg!(unix) {
        if cfg!(all(target_os = "linux", feature = "keyutils")) {
            "keyutils"
        } else if prefer_portal() {
            "portal"
        } else if cfg!(feature = "zsecret") {
            "zsecret"
        } else if cfg!(feature = "dsecret") {
            "dsecret"
        } else {
            ""
        }
    } else {
        ""
    };
    if !name.is_empty() {
        return Ok(name);
    }
    if cfg!(feature = "file") {
        return Ok("file");
    }
    if is_turso_available() {
        return Ok("turso");
    }
    Err(Error::NotSupportedByStore(
        "no known store available".to_string(),
    ))
}

/// Whether the `portal` store should be used in preference to the other Linux stores.
fn prefer_portal() -> bool {
    #[cfg(all(feature = "portal", target_os = "linux"))]
    {
        portal::is_preferred()
    }
    #[cfg(not(all(feature = "portal", target_os = "linux")))]
    false
}

/// Whether the `turso` store is available on this platform
fn is_turso_available() -> bool {
    cfg!(all(
        feature = "turso",
        target_pointer_width = "64",
        not(target_os = "ios"),
        not(target_os = "android")
    ))
}

/// Instantiate a known store and register it under its name.
///
/// Any store previously registered under the same name will be returned and replaced.
///
/// Gives an `Invalid` error if the store name is not known.
///
/// Any errors from store creation are propagated.
pub fn add_known_store(name: &str) -> Result<Option<Arc<CredentialStore>>> {
    add_known_store_with_configuration(name, &HashMap::new())
}

/// Instantiate one of the known stores and register it under the given name, passing the
/// given configuration.
///
/// Any store previously registered under the same name will be returned and replaced.
///
/// Gives an `Invalid` error if the store name is not known.
///
/// Any errors from store creation are propagated.
pub fn add_known_store_with_configuration(
    known_store: &str,
    config: &HashMap<&str, &str>,
) -> Result<Option<Arc<CredentialStore>>> {
    add_named_store(
        known_store,
        load_known_store_with_configuration(known_store, config)?,
    )
}

/// Instantiate and return one of the known stores.
///
/// Gives an `Invalid` error if the store name is not known.
///
/// Any errors from store creation are propagated.
pub fn load_known_store(known_store: &str) -> Result<Arc<CredentialStore>> {
    load_known_store_with_configuration(known_store, &HashMap::new())
}

/// Instantiate and return one of the known stores, passing the given configuration.
///
/// Gives an `Invalid` error if the store name is not known.
///
/// Any errors from store creation are propagated.
pub fn load_known_store_with_configuration(
    name: &str,
    config: &HashMap<&str, &str>,
) -> Result<Arc<CredentialStore>> {
    match name {
        "android" => load_android(config),
        "dsecret" => load_dsecret(config),
        "file" => load_file(config),
        "keychain" => load_keychain(config),
        "keyutils" => load_keyutils(config),
        "portal" => load_portal(config),
        "protected" => load_protected(config),
        "sample" => load_sample(config),
        "turso" => load_turso(config),
        "windows" => load_windows(config),
        "zsecret" => load_zsecret(config),
        _ => {
            let ok = KNOWN_STORES.join(", ");
            let err = Error::Invalid(
                format!("store name ({name})"),
                format!("must be one of: {ok}"),
            );
            Err(err)?
        }
    }
}
