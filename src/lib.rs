#![doc = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"))]

use std::collections::HashMap;
use std::sync::Arc;

pub use keyring_core::{
    CredentialStore, Error, Result, add_named_store, drop_named_store, get_default_store,
    get_named_store, set_default_store, unset_default_store,
};

#[cfg(feature = "legacy")]
pub mod legacy;
#[cfg(not(feature = "legacy"))]
pub use keyring_core::Entry;
#[cfg(feature = "legacy")]
pub use legacy::*;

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
/// Relies on [get_platform_native_known_store_name] to select the appropriate store.
///
/// If no platform-appropriate store is available, this will return a
/// [NotSupportedByStore](Error::NotSupportedByStore) error.
pub fn use_platform_native_store_as_default() -> Result<()> {
    use_platform_native_store_with_configuration_as_default(&HashMap::new())
}

/// Instantiates an appropriate "platform-native" store, passing the supplied
/// configuration, and makes it the default store.
///
/// Relies on [get_platform_native_known_store_name] to select the appropriate store.
///
/// If no platform-appropriate store is available, this will return a
/// [NotSupportedByStore](Error::NotSupportedByStore) error.
pub fn use_platform_native_store_with_configuration_as_default(
    config: &HashMap<&str, &str>,
) -> Result<()> {
    let known_store = get_platform_native_known_store_name()?;
    use_known_store_with_configuration_as_default(known_store, config)
}

/// Return the name of the "best" known store for this platform.
///
/// This is an opinionated function that will work in most cases. It always prefers
/// platform-specific stores to cross-platform stores, but it's sensitive to feature
/// enablement, so you can use compile-time features to force use of a particular store.
///
/// In a Flatpak sandbox, this prefers the `portal` store unless a Secret Service store is
/// enabled and the app has permission to use it. Because changing that permission can change
/// which store is used, it can cause an app to lose access to its existing credentials.
///
/// If no platform-appropriate store is available, this will return a
/// [NotSupportedByStore](Error::NotSupportedByStore) error.
pub fn get_platform_native_known_store_name() -> Result<&'static str> {
    if cfg!(target_os = "macos") {
        if cfg!(feature = "keychain") {
            Ok("keychain")
        } else if cfg!(feature = "protected") {
            Ok("protected")
        } else if cfg!(feature = "turso") {
            Ok("turso")
        } else {
            Err(Error::NotSupportedByStore(
                "None of the macOS stores are available".to_string(),
            ))
        }
    } else if cfg!(target_os = "ios") {
        Ok("protected")
    } else if cfg!(target_os = "android") {
        Ok("android")
    } else if cfg!(target_os = "windows") {
        if cfg!(feature = "windows") {
            Ok("windows")
        } else if cfg!(feature = "turso") {
            Ok("turso")
        } else {
            Err(Error::NotSupportedByStore(
                "None of the Windows stores are available".to_string(),
            ))
        }
    } else if cfg!(unix) {
        if prefer_portal() {
            Ok("portal")
        } else if cfg!(feature = "zsecret") {
            Ok("zsecret")
        } else if cfg!(feature = "dsecret") {
            Ok("dsecret")
        } else if cfg!(all(target_os = "linux", feature = "keyutils")) {
            Ok("keyutils")
        } else if cfg!(feature = "turso") {
            Ok("turso")
        } else {
            Err(Error::NotSupportedByStore(
                "None of the *nix stores are available".to_string(),
            ))
        }
    } else {
        Err(Error::NotSupportedByStore(format!(
            "No known store is available on {}",
            std::env::consts::OS
        )))
    }
}

/// Whether the `portal` store should be used in preference to the other *nix stores.
fn prefer_portal() -> bool {
    #[cfg(all(feature = "portal", target_os = "linux"))]
    {
        portal::is_preferred()
    }
    #[cfg(not(all(feature = "portal", target_os = "linux")))]
    false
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
