/*!
Connections to the "known" keyring stores.

For each known credential store/feature,
this module defines a `load_...` function which
instantiates that store.

As developers make new credential store modules available, they are encouraged to
submit a pull request that adds a connection here for their module. It should do the
following:

* Add a `load_...` function for the new store to this module.
* Add a short, lowercase name for the store
  to [super::KNOWN_STORES] (in alphabetical order).
* Add that name as a feature in Cargo.toml (in alphabetical order),
  and have it enable the proper dependency.
* Add the new feature to the `all_stores` feature.
* Add a branch to [super::load_known_store_with_configuration] to load the new store.
* Add code to [super::use_preferred_store_with_configuration_as_default]
  to make the store available on the appropriate platforms.

Be sure to run the `unit-test` and `leak-test` examples on your store
to make sure they work before you submit your PR. Also try using your
store in the `CLI` example.
 */

use std::collections::HashMap;
use std::format;
use std::sync::Arc;

use keyring_core::{CredentialStore, Error, Result};

/// Load the keyring-core `Sample` store.
///
/// Fails with a [NotSupportedByStore](Error::NotSupportedByStore) error
/// if the `sample` feature is not defined.
#[allow(unused_variables)]
pub fn load_sample(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(feature = "sample")]
    {
        use keyring_core::sample::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(feature = "sample"))]
    feature_failure("sample")
}

/// Use the macOS Keychain Services store.
///
/// Fails with a `NotSupportedByStore` error if the `keychain` feature
/// is not defined or this is not a supported platform.
#[allow(unused_variables)]
pub fn load_keychain(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(feature = "keychain", target_os = "macos"))]
    {
        use apple_native_keyring_store::keychain::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(all(feature = "keychain", target_os = "macos")))]
    {
        #[cfg(not(feature = "keychain"))]
        feature_failure("keychain")?;
        platform_failure("keychain")
    }
}

/// Use the iOS/macOS Protected Data store.
///
/// NOTE: macOS apps without a provisioning profile cannot use the protected store.
/// Because an app cannot check itself for a provisioning profile, we use whether the app
/// is sandboxed as a proxy for this (by checking whether the `APP_SANDBOX_CONTAINER_ID`
/// is defined as an environment variable).
///
/// Note that it is possible for apps to be sandboxed without a provisioning profile, in
/// which case this function will instantiate a store successfully, but all attempts to
/// read or write credentials will fail.
///
/// Fails with a `NotSupportedByStore` error if the `protected` feature
/// is not defined or this is not a supported platform.
#[allow(unused_variables)]
pub fn load_protected(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(feature = "protected", target_os = "macos"))]
    if std::env::var("APP_SANDBOX_CONTAINER_ID").is_ok() {
        use apple_native_keyring_store::protected::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    } else {
        Err(Error::NotSupportedByStore(
            "The macOS Protected Data store requires a provisioning profile".to_string(),
        ))
    }
    #[cfg(all(feature = "protected", target_os = "ios"))]
    {
        use apple_native_keyring_store::protected::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(all(feature = "protected", any(target_os = "macos", target_os = "ios"))))]
    {
        #[cfg(not(feature = "protected"))]
        feature_failure("protected")?;
        platform_failure("protected")
    }
}

/// Use the Linux Keyutils store.
///
/// Fails with a `NotSupportedByStore` error if the `keyutils` feature
/// is not defined or this is not a supported platform.
#[allow(unused_variables)]
pub fn load_keyutils(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(feature = "keyutils", target_os = "linux"))]
    {
        use linux_keyutils_keyring_store::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(all(feature = "keyutils", target_os = "linux")))]
    {
        #[cfg(not(feature = "keyutils"))]
        feature_failure("keyutils")?;
        platform_failure("keyutils")
    }
}

/// Use an encrypted file.
///
/// This store cannot be invoked without configuring both the encryption secret and the
/// pathname to the file (using keys `secret` and `path`, respectively).
///
/// Since configuration parameters are strings, and the secret should be a random,
/// high-entropy binary value, the secret parameter is expected to be encoded in the RFC
/// 1924 variant of Base85.
///
/// To facilitate use with an empty configuration, the two required parameters can
/// be specified via OS vars named `KEYRING_FILE_SECRET` and `KEYRING_FILE_PATH`.
#[allow(unused_variables)]
pub fn load_file(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(feature = "file", unix))]
    {
        use zeroize::Zeroizing;
        let mut secret = Zeroizing::new(String::new());
        let mut path = String::new();
        if config.is_empty() {
            if let Ok(path_var) = std::env::var("KEYRING_FILE_PATH")
                && let Ok(secret_var) = std::env::var("KEYRING_FILE_SECRET")
            {
                path = path_var;
                secret = Zeroizing::new(secret_var);
            }
        } else if let Some(path_var) = config.get("path")
            && let Some(secret_var) = config.get("secret")
        {
            path = path_var.to_string();
            secret = Zeroizing::new(secret_var.to_string());
        }
        if path.is_empty() {
            return Err(Error::Invalid(
                "path".to_string(),
                "must be supplied and non-empty".to_string(),
            ));
        }
        if secret.is_empty() {
            return Err(Error::Invalid(
                "secret".to_string(),
                "must be supplied and non-empty".to_string(),
            ));
        }
        if let Ok(binary) = base85::decode(&secret) {
            let binary = Zeroizing::new(binary);
            let store = secret_file_keyring_store::Store::new(&path, &binary)?;
            Ok(store)
        } else {
            Err(Error::Invalid(
                "secret".to_string(),
                "must be encoded via RFC 1924 Base85".to_string(),
            ))
        }
    }
    #[cfg(not(all(feature = "file", unix)))]
    {
        #[cfg(not(feature = "file"))]
        feature_failure("file")?;
        platform_failure("unix")
    }
}

/// Use an encrypted file whose key comes from the XDG Secret portal.
///
/// This store is for Flatpak apps. It doesn't require any sandbox permissions. The file is
/// `keyring.json` in the app's private data directory, unless the `path` configuration key
/// specifies a different one.
///
/// Loading this store will block if the user has to unlock their keyring. It will fail with a
/// [BadStoreFormat](Error::BadStoreFormat) error if the secret provided by the portal is not
/// the one used to create the file, which can happen if the user resets their keyring or
/// changes desktop environments.
///
/// Fails with a `NotSupportedByStore` error if the `portal` feature is not defined, this is
/// not a supported platform, or the app is not in a Flatpak sandbox.
#[allow(unused_variables)]
pub fn load_portal(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(feature = "portal", target_os = "linux"))]
    {
        crate::portal::load(config)
    }
    #[cfg(not(all(feature = "portal", target_os = "linux")))]
    {
        #[cfg(not(feature = "portal"))]
        feature_failure("portal")?;
        platform_failure("portal")
    }
}

/// Use the Secret Service store via `libdbus`.
///
/// Fails with a `NotSupportedByStore` error if the `dsecret` feature is not defined or
/// this is not a supported platform.
#[allow(unused_variables)]
pub fn load_dsecret(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(
        feature = "dsecret",
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    ))]
    {
        use dbus_secret_service_keyring_store::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(all(
        feature = "dsecret",
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    )))]
    {
        #[cfg(not(feature = "dsecret"))]
        feature_failure("dsecret")?;
        platform_failure("dsecret")
    }
}

/// Use the dbus-based Secret Service store via `zbus`.
///
/// Fails with a `NotSupportedByStore` error if the `zsecret` feature is not defined or
/// this is not a supported platform.
#[allow(unused_variables)]
pub fn load_zsecret(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(
        feature = "zsecret",
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    ))]
    {
        use zbus_secret_service_keyring_store::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(all(
        feature = "zsecret",
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    )))]
    {
        #[cfg(not(feature = "zsecret"))]
        feature_failure("zsecret")?;
        platform_failure("zsecret")
    }
}

/// Use the Windows Credential store.
///
/// Fails with a `NotSupportedByStore` error if the `windows` feature is not defined or
/// this is not a supported platform.
#[allow(unused_variables)]
pub fn load_windows(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(feature = "windows", target_os = "windows"))]
    {
        use windows_native_keyring_store::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(all(feature = "windows", target_os = "windows")))]
    {
        #[cfg(not(feature = "windows"))]
        feature_failure("windows")?;
        platform_failure("windows")
    }
}

/// Use the Android Shared Preferences store.
///
/// Shared Preference data is encrypted using the Android keystore.
///
/// Fails with a `NotSupportedByStore` error on other platforms.
#[allow(unused_variables)]
pub fn load_android(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(target_os = "android")]
    {
        use android_native_keyring_store::Store;
        let store: Arc<CredentialStore> = Store::new_with_configuration(config)?;
        Ok(store)
    }
    #[cfg(not(target_os = "android"))]
    {
        #[cfg(not(feature = "android"))]
        feature_failure("android")?;
        platform_failure("android")
    }
}

/// Use a cross-platform encrypted SQLite (Turso) database.
#[allow(unused_variables)]
pub fn load_turso(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    #[cfg(all(
        feature = "db-keystore",
        not(any(target_os = "ios", target_os = "android")),
        target_pointer_width = "64",
    ))]
    {
        use db_keystore::DbKeyStore;
        let store: Arc<CredentialStore> = DbKeyStore::new_with_modifiers(config)?;
        Ok(store)
    }
    #[cfg(not(all(
        feature = "db-keystore",
        not(any(target_os = "ios", target_os = "android")),
        target_pointer_width = "64",
    )))]
    {
        #[cfg(not(feature = "turso"))]
        feature_failure("turso")?;
        platform_failure("zsecret")
    }
}

#[allow(dead_code)]
fn feature_failure(name: &str) -> Result<Arc<CredentialStore>> {
    Err(Error::NotSupportedByStore(format!(
        "The `{name}` store requires building with the `{name}` feature"
    )))
}

#[allow(dead_code)]
fn platform_failure(name: &str) -> Result<Arc<CredentialStore>> {
    Err(Error::NotSupportedByStore(format!(
        "The `{name}` store is not available on this platform"
    )))
}
