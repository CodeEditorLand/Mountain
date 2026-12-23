//! # LibraryMountain::Environment::SecretProvider: `Secret::Provider::Trait` over the OS keyring
//!
//! ## Contract
//!
//! - `GetSecret(<ExtensionID>, <Key>) -> Result<Option<String>,
//!   Error_Common::Enum>`: reads the keyring entry under service
//!   `<app>.<ExtensionID>` and key `<Key>`; `NoEntry` returns `Ok(None)`.
//! - `StoreSecret(<ExtensionID>, <Key>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: writes the password to that entry.
//! - `DeleteSecret(<ExtensionID>, <Key>) -> Result<(), Error_Common::Enum>`:
//!   deletes the credential; `NoEntry` is treated as success.
//! - `MUST NOT` log secret values: only the extension identifier and key are
//!   logged (mechanism: the `dev_log!` call sites).
//! - Refuses keyring read/write failures with `SecretsAccess { Key, Reason }`
//!   (mechanism: `Result`); a keyring entry that cannot be opened logs a
//!   warning and returns `Ok(None)` for reads and `Ok(())` for writes/deletes.
//! - `MUST` use the local OS keyring only: the Air service exposes no
//!   `GetSecret`/`StoreSecret`/`DeleteSecret` RPCs, so there is no remote
//!   delegation path.
//! - `GetSecretKeys(<ExtensionIdentifier>)` returns the keys read or written
//!   through this environment during the current process plus the key names
//!   persisted in `<FiddeeRoot>/secrets.keys.json` across restarts (the OS
//!   keyring exposes no enumeration API); `OnDidChangeSecret(<ListenerHandle>)`
//!   records the listener through `SubscriptionProvider` under
//!   `secret.onDidChangeSecret`.
//! - A successful `StoreSecret` or `DeleteSecret` (including deleting an
//!   absent entry) sends `$onDidChangePassword({ extensionId, key })` to
//!   `cocoon-main` so the ext host fires `context.secrets.onDidChange({ key
//!   })`; failures are logged and swallowed. Only the extension id and key are
//!   logged, never the value.
//!
//! ## Limits
//!
//! - Does not validate `ExtensionIdentifier` or `Key` beyond what
//!   `keyring_core::Entry::new` rejects; a rejected entry is treated as
//!   unavailable, not as an error.
//! - The service name uses the Tauri package name, so entries are scoped to
//!   that package name.
//! - Air integration is not part of the secret path; when Air gains secret RPCs
//!   a delegation branch can be added beside the keyring calls.
//! - No dedicated Sky channel exists for secret changes; `OnDidChangeSecret`
//!   records its listener handle in the reserved `SubscriptionProvider`
//!   registry (bookkeeping only). Real delivery is the out-of-band
//!   `$onDidChangePassword` notification above, which the ext host maps to
//!   `context.secrets.onDidChange`.
//! - The notification is fire-and-forget: when Cocoon is not connected the
//!   change event is dropped, while the keyring write/delete still succeeds.
//! - The persisted key index stores only extension ids and key names, never
//!   values; a delete removes the key name, a failed keyring write still
//!   records the attempted key name, and the index write is best-effort
//!   (a write failure is swallowed). A key created outside this host (another
//!   client writing the same keyring entry) is not in the index until this
//!   host reads or writes it.

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::Trait as _,
};
use async_trait::async_trait;
use keyring_core::{Entry, Error as KeyringError};
use serde_json::json;

use super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Sends `$onDidChangePassword` to `cocoon-main` after a secret write/delete.
///
/// Only the extension identifier and key cross the wire; the secret value is
/// never included or logged. A missing extension host is logged and swallowed.
async fn NotifySecretChanged(
	ExtensionIdentifier:&str,

	Key:&str,
) {
	if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),

		"$onDidChangePassword".to_string(),

		json!({
			"extensionId": ExtensionIdentifier,

			"key": Key,
		}),
	)
	.await
	{
		dev_log!(
			"storage-verbose",
			"warn: [SecretProvider] $onDidChangePassword notify failed for \
			 ext '{}' key '{}': {:?}",
			ExtensionIdentifier,
			Key,
			Error
		);
	}
}

/// Constructs the service name for the keyring entry.
fn GetKeyringServiceName(
	Environment:&MountainEnvironment,

	ExtensionIdentifier:&str,
) -> String {
	format!(
		"{}.{}",
		Environment.ApplicationHandle.package_info().name,
		ExtensionIdentifier
	)
}

/// Records `Key` as known for `ExtensionIdentifier` in the session key
/// registry. The OS keyring has no enumeration API, so this registry is the
/// host's view of the keys read or written during the current process
/// lifetime.
fn RecordSecretKey(
	Environment:&MountainEnvironment,

	ExtensionIdentifier:&str,

	Key:&str,
) {
	let Registry = &Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.SecretKeys;

	if !Registry.Contains(ExtensionIdentifier) {
		let _ = Registry.Insert(
			ExtensionIdentifier.to_string(),
			json!({ "keys": [] }),
		);
	}

	let _ = Registry.UpdateEntry(ExtensionIdentifier, |Entry| {
		let Keys = Entry
			.entry("keys".to_string())
			.or_insert_with(|| json!([]));

		if let Some(Array) = Keys.as_array_mut() {
			if !Array
				.iter()
				.any(|Existing| Existing.as_str() == Some(Key))
			{
				Array.push(json!(Key));
			}
		}
	});

	Persist_Key(ExtensionIdentifier, Key, true);
}

/// Removes `Key` from the session key registry for `ExtensionIdentifier`.
fn ForgetSecretKey(
	Environment:&MountainEnvironment,

	ExtensionIdentifier:&str,

	Key:&str,
) {
	let Registry = &Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.SecretKeys;

	let _ = Registry.UpdateEntry(ExtensionIdentifier, |Entry| {
		if let Some(Array) = Entry.get_mut("keys").and_then(|Keys| Keys.as_array_mut())
		{
			Array.retain(|Existing| Existing.as_str() != Some(Key));
		}
	});

	Persist_Key(ExtensionIdentifier, Key, false);
}

/// The persisted secret-key index path: extension id -> `{ keys: [...] }`.
///
/// Only key names are stored; values stay in the OS keyring.
fn Keys_Path() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("secrets.keys.json")
}

/// Reads the persisted key index; a missing or malformed file is empty.
fn Load_Key_Index() -> serde_json::Map<String, Value> {
	match std::fs::read_to_string(Keys_Path()) {
		Ok(Text) => match serde_json::from_str::<Value>(&Text) {
			Ok(Value::Object(Entries)) => Entries,

			_ => serde_json::Map::new(),
		},

		Err(_) => serde_json::Map::new(),
	}
}

/// Writes the persisted key index atomically, best-effort.
fn Save_Key_Index(Entries:&serde_json::Map<String, Value>) {
	let Target = Keys_Path();

	if let Some(Parent) = Target.parent() {
		let _ = std::fs::create_dir_all(Parent);
	}

	let Text = serde_json::to_string_pretty(&Value::Object(Entries.clone()))
		.unwrap_or_else(|_| "{}".to_string());

	let Temp = Target.with_extension("json.tmp");

	if std::fs::write(&Temp, &Text).is_err() {
		let _ = std::fs::write(&Target, &Text);

		return;
	}

	if std::fs::rename(&Temp, &Target).is_err() {
		let _ = std::fs::remove_file(&Target);

		if std::fs::rename(&Temp, &Target).is_err() {
			let _ = std::fs::remove_file(&Temp);

			let _ = std::fs::write(&Target, &Text);
		}
	}
}

/// Records or forgets one key name in the persisted key index.
fn Persist_Key(ExtensionIdentifier:&str, Key:&str, Present:bool) {
	let mut Entries = Load_Key_Index();

	let Entry = Entries
		.entry(ExtensionIdentifier.to_string())
		.or_insert_with(|| json!({ "keys": [] }));

	if let Some(Array) =
		Entry.get_mut("keys").and_then(|Keys| Keys.as_array_mut())
	{
		if Present {
			if !Array.iter().any(|Existing| Existing.as_str() == Some(Key)) {
				Array.push(json!(Key));
			}
		} else {
			Array.retain(|Existing| Existing.as_str() != Some(Key));
		}
	}

	Save_Key_Index(&Entries);
}

#[async_trait]
impl Secret::Provider::Trait for MountainEnvironment {
	/// Retrieves a secret from the OS keychain.
	///
	/// Returns `Ok(None)` when the entry does not exist.
	///
	/// # Errors
	///
	/// Returns `SecretsAccess` when the keyring reports an error other than
	/// `NoEntry`.
	async fn GetSecret(
		&self,

		ExtensionIdentifier:String,

		Key:String,
	) -> Result<Option<String>, Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[SecretProvider] Getting secret for ext: '{}', key: '{}'",
			ExtensionIdentifier,
			Key
		);

		dev_log!(
			"storage-verbose",
			"[SecretProvider] Using local keyring for ext: '{}'",
			ExtensionIdentifier
		);

		let ServiceName = GetKeyringServiceName(self, &ExtensionIdentifier);

		let Entry = M!(Take_Keyring(
			Entry::new(&ServiceName, &Key),
			e,
			Key,
			"warn: [SecretProvider] Keyring unavailable for key '{}', \
			 returning None",
			return Ok(None)
		));

		match Entry.get_password() {
			Ok(Password) => {
				RecordSecretKey(self, &ExtensionIdentifier, &Key);

				Ok(Some(Password))
			},

			Err(KeyringError::NoEntry) => Ok(None),

			Err(Error) => {
				Err(Error_Common::Enum::SecretsAccess {
					Key,
					Reason:Error.to_string(),
				})
			},
		}
	}

	/// Stores a secret in the OS keychain.
	///
	/// # Errors
	///
	/// Returns `SecretsAccess` when the keyring refuses the write.
	async fn StoreSecret(
		&self,

		ExtensionIdentifier:String,

		Key:String,

		Value:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[SecretProvider] Storing secret for ext: '{}', key: '{}'",
			ExtensionIdentifier,
			Key
		);

		dev_log!(
			"storage-verbose",
			"[SecretProvider] Using local keyring for ext: '{}'",
			ExtensionIdentifier
		);

		let ServiceName = GetKeyringServiceName(self, &ExtensionIdentifier);

		let Entry = M!(Take_Keyring(
			Entry::new(&ServiceName, &Key),
			e,
			Key,
			"warn: [SecretProvider] Keyring unavailable for key '{}', cannot \
			 store",
			return Ok(())
		));

		Entry.set_password(&Value).map_err(|Error| {
			Error_Common::Enum::SecretsAccess {
				Key:Key.clone(),
				Reason:Error.to_string(),
			}
		})?;

		RecordSecretKey(self, &ExtensionIdentifier, &Key);

		NotifySecretChanged(&ExtensionIdentifier, &Key).await;

		Ok(())
	}

	/// Deletes a secret from the OS keychain.
	///
	/// Idempotent: removing a non-existent entry is treated as success.
	///
	/// # Errors
	///
	/// Returns `SecretsAccess` when the keyring reports an error other than
	/// `NoEntry`.
	async fn DeleteSecret(
		&self,

		ExtensionIdentifier:String,

		Key:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"storage-verbose",
			"[SecretProvider] Deleting secret for ext: '{}', key: '{}'",
			ExtensionIdentifier,
			Key
		);

		dev_log!(
			"storage-verbose",
			"[SecretProvider] Using local keyring for ext: '{}'",
			ExtensionIdentifier
		);

		let ServiceName = GetKeyringServiceName(self, &ExtensionIdentifier);

		let Entry = M!(Take_Keyring(
			Entry::new(&ServiceName, &Key),
			e,
			Key,
			"warn: [SecretProvider] Keyring unavailable for key '{}', cannot \
			 delete",
			return Ok(())
		));

		match Entry.delete_credential() {
			Ok(_) | Err(KeyringError::NoEntry) => {
				ForgetSecretKey(self, &ExtensionIdentifier, &Key);

				NotifySecretChanged(&ExtensionIdentifier, &Key).await;

				Ok(())
			},

			Err(Error) => {
				Err(Error_Common::Enum::SecretsAccess {
					Key,
					Reason:Error.to_string(),
				})
			},
		}
	}

	/// Returns the secret keys known for `ExtensionIdentifier`.
	///
	/// The OS keyring offers no key enumeration API, so the answer is the
	/// session registry of keys read or written through this environment plus
	/// the key names persisted in `secrets.keys.json` by earlier runs.
	async fn GetSecretKeys(
		&self,

		ExtensionIdentifier:String,
	) -> Result<Vec<String>, Error_Common::Enum> {
		let Keys = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.SecretKeys
			.Get(&ExtensionIdentifier)
			.and_then(|Entry| {
				Entry
					.get("keys")
					.and_then(|Keys| Keys.as_array())
					.map(|Array| {
						Array
							.iter()
							.filter_map(|Key| Key.as_str().map(str::to_string))
							.collect()
					})
			})
			.unwrap_or_default();

		let Persisted:Vec<String> = Load_Key_Index()
			.get(&ExtensionIdentifier)
			.and_then(|Entry| Entry.get("keys"))
			.and_then(|Keys| Keys.as_array())
			.map(|Array| {
				Array
					.iter()
					.filter_map(|Key| Key.as_str().map(str::to_string))
					.collect()
			})
			.unwrap_or_default();

		let mut Merged = Keys;

		for Key in Persisted {
			if !Merged.contains(&Key) {
				Merged.push(Key);
			}
		}

		Ok(Merged)
	}

	/// Subscribes to secret changes for `ListenerHandle`.
	async fn OnDidChangeSecret(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"secret.onDidChangeSecret",
			ListenerHandle,
		);

		Ok(())
	}
}
