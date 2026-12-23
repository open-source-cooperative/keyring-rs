/*!
Support for the `portal` store, which is for use by Flatpak apps.

The [XDG Secret portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Secret.html)
doesn't store credentials. Instead, it gives each sandboxed app a stable secret of its own.
The `portal` store uses that secret to encrypt a file in the app's private data directory.
 */

use std::collections::HashMap;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;

use keyring_core::attributes::parse_attributes;
use keyring_core::error::PlatformError;
use keyring_core::{CredentialStore, Error, Result};
use secret_file_keyring_store::Store;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{Fd, OwnedObjectPath, OwnedValue, Value};
use zeroize::Zeroizing;

/// Load the `portal` store. See [load_portal](crate::load_portal) for details.
pub(crate) fn load(config: &HashMap<&str, &str>) -> Result<Arc<CredentialStore>> {
    let mods = parse_attributes(&["+path"], Some(config))?;
    if flatpak_info().is_none() {
        return Err(Error::NotSupportedByStore(
            "The `portal` store is only available inside a Flatpak sandbox".to_string(),
        ));
    }
    let path = match mods.get("path") {
        Some(path) => PathBuf::from(path),
        None => default_path()?,
    };
    let secret = get_app_secret().map_err(Error::NoStorageAccess)?;
    let store: Arc<CredentialStore> = Store::new(path, &secret)?;
    Ok(store)
}

/// The contents of the info file found in every Flatpak sandbox.
fn flatpak_info() -> Option<String> {
    std::fs::read_to_string("/.flatpak-info").ok()
}

/// The default keyring file, in the app's private data directory.
fn default_path() -> Result<PathBuf> {
    match std::env::var_os("XDG_DATA_HOME") {
        Some(dir) if !dir.is_empty() => Ok(PathBuf::from(dir).join("keyring.json")),
        _ => Err(Error::Invalid(
            "path".to_string(),
            "must be specified if XDG_DATA_HOME is not set".to_string(),
        )),
    }
}

/// Get this app's secret from the portal.
///
/// This uses a separate thread because blocking `zbus` calls can panic in async code.
fn get_app_secret() -> std::result::Result<Zeroizing<Vec<u8>>, PlatformError> {
    std::thread::Builder::new()
        .name("keyring-portal".to_string())
        .spawn(|| {
            let mut reader = request_app_secret()?;
            // leave room for the whole secret, because reallocation would leak it
            let mut secret = Zeroizing::new(Vec::with_capacity(256));
            reader.read_to_end(&mut secret)?;
            Ok(secret)
        })?
        .join()
        .unwrap_or_else(|_| Err("The Secret portal request panicked".into()))
}

/// Ask the portal for this app's secret, returning the socket to read it from.
///
/// This doesn't use `ashpd` because that crate can only be built for one async runtime,
/// and it might not be the one that the client app needs.
fn request_app_secret() -> std::result::Result<UnixStream, PlatformError> {
    let destination = "org.freedesktop.portal.Desktop";
    let path = "/org/freedesktop/portal/desktop";
    let token = "keyring";

    let connection = Connection::session()?;
    let sender = connection
        .unique_name()
        .ok_or("The session bus did not assign a name")?
        .trim_start_matches(':')
        .replace('.', "_");

    // subscribe to the response before making the request, so it can't be missed
    let request = Proxy::new(
        &connection,
        destination,
        format!("{path}/request/{sender}/{token}"),
        "org.freedesktop.portal.Request",
    )?;
    let mut responses = request.receive_signal("Response")?;

    let portal = Proxy::new(
        &connection,
        destination,
        path,
        "org.freedesktop.portal.Secret",
    )?;
    let (reader, writer) = UnixStream::pair()?;
    let options = HashMap::from([("handle_token", Value::from(token))]);
    let _: OwnedObjectPath = portal.call("RetrieveSecret", &(Fd::from(&writer), options))?;
    drop(writer);

    let response = responses.next().ok_or("The session bus disconnected")?;
    let (code, _): (u32, HashMap<String, OwnedValue>) = response.body().deserialize()?;
    match code {
        0 => Ok(reader),
        1 => Err("The Secret portal request was cancelled".into()),
        _ => Err("The Secret portal request failed".into()),
    }
}
