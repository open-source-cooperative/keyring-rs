//! A simple, all-in-one password/secret manager.
//!
//! This module provides the [AutoEntry] structure for setting and getting text or binary
//! secrets. Its methods match those provided by the [keyring-core
//! library's](https://crates.io/crates/keyring-core) [Entry](keyring_core::Entry)
//! structure, and an appropriate credential store is automatically chosen and managed.
//!
//! If you import the `AutoEntry` structure under the name `Entry`, and you enable
//! features for the credential stores you normally use, legacy `keyring` code will
//! work without modification.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

use keyring_core::{CredentialStore, Result, get_default_store, set_default_store};

/// Get the default credential store, setting one if necessary.
///
/// If there is a default store, this returns it. If there isn't, it loads the
/// preferred store named by [get_preferred_store_name](super::get_preferred_store_name),
/// sets that as the default store, and returns it.
///
/// If the preferred store load fails with an error, that error is returned. If you
/// think that failure is a temporary one, you can try again later.
pub fn ensure_default_store() -> Result<Arc<CredentialStore>> {
    static MUTEX: Mutex<()> = Mutex::new(());
    // prevent races between simultaneous calls
    let _guard = MUTEX
        .lock()
        .expect("Poisoned mutex in keyring-core::AutoEntry::initialize; please report a bug!");
    if let Some(store) = get_default_store() {
        return Ok(store);
    }
    let name = super::get_preferred_store_name()?;
    let store = super::load_known_store(name)?;
    set_default_store(store.clone());
    Ok(store)
}

/// A named entry in an automatically selected credential store.
///
/// These objects are wrappers for the [Entry](keyring_core::Entry) objects defined by the
/// [keyring-core library](https://crates.io/crates/keyring-core). We do this to make use
/// of the functionality of entries while overriding their constructor.
#[non_exhaustive] // don't let external clients construct Entry objects directly
#[derive(Debug)]
pub struct AutoEntry {
    /// The wrapped [keyring_core::Entry] object.
    pub inner: keyring_core::Entry,
}

impl AutoEntry {
    /// Create a new entry in the default credential store.
    ///
    /// If a default credential store has not yet been set, it will be set to the
    /// preferred store for this platform (see [ensure_default_store]).
    ///
    /// For details about the service and username arguments, see the
    /// [Keyring wiki](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring).
    ///
    /// For details about possible errors, see [keyring_core::Entry::new]. If you get a
    /// [NoDefaultStore](keyring-core::Error::NoDefaultStore) error, it means that there
    /// are no known stores available for this platform.
    pub fn new(service: &str, username: &str) -> Result<Self> {
        match ensure_default_store() {
            Ok(store) => {
                let inner = keyring_core::Entry::new_in_store(&store, service, username)?;
                Ok(Self { inner })
            }
            Err(e) => Err(e),
        }
    }

    /// Create a new entry with the given modifiers in the default credential store.
    ///
    /// If a default credential store has not yet been set, it will be set to the
    /// preferred store for this platform (see [ensure_default_store]).
    ///
    /// For details about the `service`, `username`, and `modifiers` arguments, see the
    /// [Keyring wiki](https://github.com/open-source-cooperative/keyring-rs/wiki/Keyring).
    ///
    /// For details about possible errors, see [keyring_core::Entry::new_with_modifiers].
    /// If you get a [NoDefaultStore](keyring-core::Error::NoDefaultStore) error, it means
    /// that there are no known stores available for this platform.
    pub fn new_with_modifiers(
        service: &str,
        username: &str,
        modifiers: &HashMap<&str, &str>,
    ) -> Result<Self> {
        match ensure_default_store() {
            Ok(store) => {
                let inner = keyring_core::Entry::new_in_store_with_modifiers(
                    &store, service, username, modifiers,
                )?;
                Ok(Self { inner })
            }
            Err(e) => Err(e),
        }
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

#[cfg(test)]
mod tests {
    use super::AutoEntry;
    use keyring_core::Error::NotSupportedByStore;
    use keyring_core::{get_default_store, set_default_store};
    use std::collections::HashMap;

    #[test]
    fn test_match_inner() {
        set_default_store(keyring_core::mock::Store::new().unwrap());
        let entry = AutoEntry::new("svc", "user").unwrap();
        assert!(get_default_store().unwrap().vendor().contains("Mock"));
        let inner = &entry.inner;
        entry.set_password("password").unwrap();
        assert_eq!(inner.get_password().unwrap(), "password");
        inner.set_secret("secret".as_bytes()).unwrap();
        assert_eq!(entry.get_secret().unwrap(), "secret".as_bytes());
        let inner_cred = entry.get_credential().unwrap();
        let inner_mock: &keyring_core::mock::Cred =
            inner_cred.inner.as_any().downcast_ref().unwrap();
        inner_mock.set_error(NotSupportedByStore("mock".to_string()));
        assert!(matches!(
            entry.get_attributes(),
            Err(NotSupportedByStore(_))
        ));
        entry.get_attributes().unwrap();
        assert!(matches!(
            entry.update_attributes(&HashMap::new()),
            Err(NotSupportedByStore(_))
        ));
        let spec = HashMap::from([("service", "svc"), ("user", "user")]);
        let result = AutoEntry::search(&spec).unwrap();
        assert_eq!(result.len(), 1);
        inner_mock.set_error(NotSupportedByStore("mock".to_string()));
        assert!(matches!(
            entry.delete_credential(),
            Err(NotSupportedByStore(_))
        ));
        entry.delete_credential().unwrap();
        let result = AutoEntry::search(&spec).unwrap();
        assert_eq!(result.len(), 0);
    }
}
