//! A simple, all-in-one password/secret manager.
//!
//! This module provides a simple interface for setting and getting text or binary
//! secrets. The provided interface is a subset of the functionality provided by the
//! [keyring-core library](https://crates.io/crates/keyring-core), and an appropriate
//! platform-specific credential store is automatically chosen and managed.
//!
//! Linking your application with this crate using the `autoselect` feature allows your app to
//! use the exported [Entry] type to set, get, and delete secrets without first setting
//! your default credential store. The logic for which credential store is used depends
//! both on the platform and on the stores whose features have been enabled; see
//! [get_preferred_known_store_name](super::get_preferred_store_name) for details.
//! You must enable at least one store on each platform you are targeting.
use std::collections::HashMap;
use std::sync::LazyLock;

use super::{Error, Result};

/// A named entry in a credential store.
///
/// The [Entry] objects defined here are simply wrappers for the
/// [Entry](keyring_core::Entry) objects defined by the [keyring-core
/// library](https://crates.io/crates/keyring-core). We do this to make use of the
/// functionality of entries while overriding their constructor.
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
        if SET_CREDENTIAL_STORE_RESULT.is_err() {
            return Err(Error::NoDefaultStore);
        }
        let inner = keyring_core::Entry::new(service, username)?;
        Ok(Self { inner })
    }

    /// Return the results of the (one-time) credential store initialization that's
    /// done on the first call to [Entry::new].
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
        &SET_CREDENTIAL_STORE_RESULT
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

static SET_CREDENTIAL_STORE_RESULT: LazyLock<Result<()>> = LazyLock::new(set_credential_store);

fn set_credential_store() -> Result<()> {
    if keyring_core::get_default_store().is_some() {
        return Ok(());
    }
    super::use_preferred_store_as_default()
}

#[cfg(test)]
mod tests {
    use super::Entry;
    use keyring_core::Error::NotSupportedByStore;
    use keyring_core::{get_default_store, set_default_store};
    use std::collections::HashMap;

    #[test]
    fn test_new_after_setting_default_store() {
        set_default_store(keyring_core::mock::Store::new().unwrap());
        assert!(Entry::store_status().is_ok());
        assert!(get_default_store().unwrap().vendor().contains("Mock"));
        let entry = Entry::new("svc", "usr");
        assert!(entry.is_ok());
    }

    #[test]
    fn test_match_inner() {
        set_default_store(keyring_core::mock::Store::new().unwrap());
        let entry = Entry::new("svc", "user").unwrap();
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
        let result = Entry::search(&HashMap::new()).unwrap();
        assert_eq!(result.len(), 1);
        inner_mock.set_error(NotSupportedByStore("mock".to_string()));
        assert!(matches!(
            entry.delete_credential(),
            Err(NotSupportedByStore(_))
        ));
        entry.delete_credential().unwrap();
        let result = Entry::search(&HashMap::new()).unwrap();
        assert_eq!(result.len(), 1);
    }
}
