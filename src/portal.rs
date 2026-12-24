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

use zeroize::Zeroizing;

use keyring_core::attributes::parse_attributes;
use keyring_core::error::PlatformError;
use keyring_core::{CredentialStore, Error, Result};

use secret_file_keyring_store::Store;
use zbus::{Connection, Fd, OwnedObjectPath, OwnedVariant, Variant};

/// Whether this process is in a Flatpak sandbox that should use the `portal` store.
///
/// Apps with permission to use the Secret Service should keep using it, because that's where
/// their existing credentials are. We check the permission, rather than whether the service
/// is running, so that an outage doesn't cause apps to switch stores.
pub(crate) fn is_preferred() -> bool {
    let has_secret_service = cfg!(any(feature = "dsecret", feature = "zsecret"));
    flatpak_info().is_some_and(|info| !(has_secret_service && allows_secret_service(&info)))
}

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

/// Whether the given Flatpak info includes permission to use the Secret Service.
fn allows_secret_service(info: &str) -> bool {
    let mut group = "";
    for line in info.lines() {
        if line.starts_with('[') {
            group = line;
        } else if let Some((key, value)) = line.split_once('=') {
            let allowed = match group {
                "[Context]" => key == "sockets" && value.split(';').any(|s| s == "session-bus"),
                "[Session Bus Policy]" => {
                    matches!(value, "talk" | "own") && matches_name(key, "org.freedesktop.secrets")
                }
                _ => false,
            };
            if allowed {
                return true;
            }
        }
    }
    false
}

/// Whether a Flatpak bus name pattern matches a name. (`a.b.*` matches both `a.b` and `a.b.c`.)
fn matches_name(pattern: &str, name: &str) -> bool {
    match pattern.strip_suffix(".*") {
        Some(prefix) => name
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('.')),
        None => pattern == name,
    }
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
fn get_app_secret() -> std::result::Result<Zeroizing<Vec<u8>>, PlatformError> {
    let mut reader = zbus::block_on(request_app_secret())?;
    // leave room for the whole secret, because reallocation would leak it
    let mut secret = Zeroizing::new(Vec::with_capacity(256));
    reader.read_to_end(&mut secret)?;
    Ok(secret)
}

#[zbus::proxy(
    interface = "org.freedesktop.portal.Secret",
    default_service = "org.freedesktop.portal.Desktop",
    default_path = "/org/freedesktop/portal/desktop"
)]
trait Secret {
    fn retrieve_secret(
        &self,
        fd: Fd<'_>,
        options: HashMap<&str, Variant<'_>>,
    ) -> zbus::Result<OwnedObjectPath>;
}

#[zbus::proxy(
    interface = "org.freedesktop.portal.Request",
    default_service = "org.freedesktop.portal.Desktop"
)]
trait Request {
    #[zbus(signal)]
    fn response(&self, response: u32, results: HashMap<String, OwnedVariant>) -> zbus::Result<()>;
}

/// Ask the portal for this app's secret, returning the socket to read it from.
///
/// This doesn't use `ashpd` because that crate can only be built for one async runtime,
/// and it might not be the one that the client app needs.
async fn request_app_secret() -> std::result::Result<UnixStream, PlatformError> {
    use ordered_stream::OrderedStreamExt;

    let connection = Connection::session().await?;

    // SENDER is the caller's unique name, with the initial ':' removed and all '.' replaced by '_'
    let sender = connection
        .unique_name()
        .ok_or("The session bus did not assign a name")?
        .trim_start_matches(':')
        .replace('.', "_");

    // TOKEN is a unique token that the caller provided
    // <snip> it is a good idea to use a per-library prefix combined with a random number.
    let handle_token = format!("keyring_{}", fastrand::u64(..));

    // The handle will be of the form /org/freedesktop/portal/desktop/request/SENDER/TOKEN
    let expected_handle =
        format!("/org/freedesktop/portal/desktop/request/{sender}/{handle_token}");
    let request = RequestProxy::builder(&connection)
        .path(expected_handle.as_str())
        .build()
        .await?;
    let mut responses = request.receive_response().await?;

    let (reader, writer) = UnixStream::pair()?;
    let options = HashMap::from([("handle_token", Variant::from(handle_token))]);
    let handle = SecretProxy::new(&connection)
        .await?
        .retrieve_secret(Fd::from(&writer), options)
        .await?;
    drop(writer);

    // It is recommended that the caller should verify that the returned handle is what it expected
    if handle.as_str() != expected_handle {
        return Err("The Secret portal returned an unexpected handle".into());
    }

    let response = responses
        .next()
        .await
        .ok_or("The session bus disconnected")?;
    let args = response.args()?;
    let status = *args.response();
    match status {
        0 => Ok(reader),
        1 => Err("The Secret portal request was cancelled".into()),
        _ => Err("The Secret portal request failed".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{allows_secret_service, matches_name};

    #[test]
    fn test_secret_service_permission() {
        for (info, expected) in [
            ("", false),
            ("[Application]\nname=org.example.App\n", false),
            ("[Context]\nsockets=x11;wayland;\n", false),
            ("[Context]\nsockets=x11;session-bus;\n", true),
            ("[Context]\nsockets=x11;!session-bus;\n", false),
            ("[Session Bus Policy]\norg.freedesktop.secrets=talk\n", true),
            ("[Session Bus Policy]\norg.freedesktop.secrets=own\n", true),
            ("[Session Bus Policy]\norg.freedesktop.secrets=see\n", false),
            (
                "[Session Bus Policy]\norg.freedesktop.secrets=none\n",
                false,
            ),
            ("[Session Bus Policy]\norg.freedesktop.*=talk\n", true),
            (
                "[Session Bus Policy]\norg.freedesktop.Notifications=talk\n",
                false,
            ),
            ("[System Bus Policy]\norg.freedesktop.secrets=talk\n", false),
        ] {
            assert_eq!(allows_secret_service(info), expected, "{info}");
        }
    }

    #[test]
    fn test_name_matching() {
        assert!(matches_name("org.foo", "org.foo"));
        assert!(matches_name("org.foo.*", "org.foo"));
        assert!(matches_name("org.foo.*", "org.foo.bar.baz"));
        assert!(!matches_name("org.foo.*", "org.foobar"));
        assert!(!matches_name("org.foo", "org.foo.bar"));
    }
}
