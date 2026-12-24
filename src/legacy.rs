//! A simple, all-in-one password/secret manager.
//!
//! This module provides a simple interface for setting and getting text or binary secrets
//! on macOS, Windows, and *nix operating systems. The provided interface is a subset of
//! the functionality provided by the [keyring-core
//! library](https://crates.io/crates/keyring-core), and an appropriate platform-specific
//! credential store is automatically chosen and managed.
//!
//! * On macOS, the secure credential store is Keychain Services.
//! * On Windows, the secure credential store is the Windows Credential Manager.
//! * On *nix operating systems, the secure credential store is the Secret Service,
//!   accessed via `zbus`. (This won't work in a sandboxed or mobile environment.)
//! * In Flatpak apps without permission to use the Secret Service, the secure credential
//!   store is an encrypted file whose key comes from the Secret portal.
//!
//! Linking your application with this crate using the `legacy` feature allows your app
//! to use the exported [Entry] type to set, get, and delete secrets.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use super::{Error, Result};

/// A named entry in a credential store.
///
/// The [Entry] objects defined here are simply wrappers for the [Entry](keyring_core::Entry) objects
/// defined by the [keyring-core library](https://crates.io/crates/keyring-core). We do this
/// to make use of the functionality of entries while overriding their constructor.
#[non_exhaustive] // don't let external clients construct Entry objects directly
#[derive(Debug)]
pub struct Entry {
    /// The wrapped [keyring_core::Entry] object.
    pub inner: keyring_core::Entry,
}

impl Entry {
    /// Create a new entry in the platform-specific credential store.
    ///
    /// For details about the service and username arguments, see the
    /// [Keyring wiki](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring).
    ///
    /// For details about possible errors, see [keyring_core::Entry::new]. If you get a
    /// [NoDefaultStore](Error::NoDefaultStore) error, it means that the platform-specific
    /// credential store could not be initialized. (See [Entry::store_status].)
    pub fn new(service: &str, username: &str) -> Result<Self> {
        if Self::store_status().is_err() {
            return Err(Error::NoDefaultStore);
        }
        let inner = keyring_core::Entry::new(service, username)?;
        Ok(Self { inner })
    }

    /// Initialize the credential store if needed and return its status.
    ///
    /// After a failure, both this method and [Entry::new] retry initialization.
    /// Until initialization succeeds, this method returns the first error.
    ///
    /// If this is `Ok(())`, then the credential store is available. If this is an
    /// [Invalid](Error::Invalid) error with `platform` as the invalid parameter, then it
    /// indicates that your runtime platform is not supported by this feature. Any other
    /// error is one that came back from the attempted credential store initialization.
    ///
    /// Note that calling this function will initialize the credential store if that
    /// hasn't already been done. So if you want to do runtime checking of credential
    /// store initialization without first creating an entry, you can just call this
    /// function before [Entry::new].
    pub fn store_status() -> &'static Result<()> {
        static INITIALIZED: Mutex<bool> = Mutex::new(false);
        static FIRST_ERROR: OnceLock<Result<()>> = OnceLock::new();

        let mut initialized = INITIALIZED
            .lock()
            .expect("Credential store initialization panicked");
        if !*initialized {
            if let Err(err) = set_credential_store() {
                return FIRST_ERROR.get_or_init(|| Err(err));
            }
            *initialized = true;
        }
        &Ok(())
    }

    /// Set the password for this entry.
    ///
    /// See [keyring_core::Entry::set_password] for details.
    pub fn set_password(&self, password: &str) -> Result<()> {
        self.inner.set_password(password)
    }

    /// Set the secret for this entry.
    ///
    /// See [keyring_core::Entry::set_secret] for details.
    pub fn set_secret(&self, secret: &[u8]) -> Result<()> {
        self.inner.set_secret(secret)
    }

    /// Get the password for this entry.
    ///
    /// See [keyring_core::Entry::get_password] for details.
    pub fn get_password(&self) -> Result<String> {
        self.inner.get_password()
    }

    /// Get the secret for this entry.
    ///
    /// See [keyring_core::Entry::get_secret] for details.
    pub fn get_secret(&self) -> Result<Vec<u8>> {
        self.inner.get_secret()
    }

    /// Delete the credential associated with this entry.
    ///
    /// See [keyring_core::Entry::delete_credential] for details.
    pub fn delete_credential(&self) -> Result<()> {
        self.inner.delete_credential()
    }

    /// Get a wrapper for the credential associated with this entry.
    ///
    /// See [keyring_core::Entry::get_credential] for details.
    pub fn get_credential(&self) -> Result<Self> {
        Ok(Self {
            inner: self.inner.get_credential()?,
        })
    }

    /// Get the attributes associated with this entry.
    ///
    /// See [keyring_core::Entry::get_attributes] for details.
    pub fn get_attributes(&self) -> Result<HashMap<String, String>> {
        self.inner.get_attributes()
    }

    /// Update the attributes associated with this entry.
    ///
    /// See [keyring_core::Entry::update_attributes] for details.
    pub fn update_attributes(&self, attributes: &HashMap<&str, &str>) -> Result<()> {
        self.inner.update_attributes(attributes)
    }

    /// Search the default credential store.
    ///
    /// See [keyring_core::Entry::search] for details.
    pub fn search(spec: &HashMap<&str, &str>) -> Result<Vec<Self>> {
        keyring_core::Entry::search(spec)?
            .into_iter()
            .map(|entry| Ok(Self { inner: entry }))
            .collect()
    }
}

fn set_credential_store() -> Result<()> {
    if keyring_core::get_default_store().is_some() {
        return Ok(());
    }
    if cfg!(target_os = "macos") {
        super::use_known_store_as_default("keychain")
    } else if cfg!(target_os = "windows") {
        super::use_known_store_as_default("windows")
    } else if super::prefer_portal() {
        super::use_known_store_as_default("portal")
    } else if cfg!(unix) {
        super::use_known_store_as_default("zsecret")
    } else {
        Err(Error::Invalid(
            "platform".to_string(),
            "must be macOS, Windows, or a *nix variant".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::Entry;
    use keyring_core::{get_default_store, set_default_store};

    #[test]
    fn test_new_after_setting_default_store() {
        set_default_store(keyring_core::mock::Store::new().unwrap());
        assert!(Entry::store_status().is_ok());
        assert!(get_default_store().unwrap().vendor().contains("Mock"));
        let entry = Entry::new("svc", "usr");
        assert!(entry.is_ok());
    }
}
