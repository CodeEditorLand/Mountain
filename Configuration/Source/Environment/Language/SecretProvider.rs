//! # LibraryMountain::Environment::Language::SecretProvider: `Secret::Provider::Trait` over the OS keyring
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
//! - `MUST` select the platform keyring default store once on first secret use
//!   through `EnsureKeyringStore::Fn()` before any `keyring_core::Entry::new`
//!   call; the boot prelude never touches the keyring (mechanism: the
//!   `EnsureKeyringStore::Fn()` call at the top of `GetSecret`, `StoreSecret`
//!   and `DeleteSecret`).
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
//! - A successful `StoreSecret` or `DeleteSecret` (including deleting an absent
//!   entry) sends `$onDidChangePassword({ extensionId, key })` to `cocoon-main`
//!   so the ext host fires `context.secrets.onDidChange({ key })`; failures are
//!   logged and swallowed. Only the extension id and key are logged, never the
//!   value.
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
//!   values; a delete removes the key name, a failed keyring write records
//!   nothing because `RecordSecretKey` runs only after `set_password` succeeds,
//!   and the index write is best-effort (a write failure is swallowed). A key
//!   created outside this host (another client writing the same keyring entry)
//!   is not in the index until this host reads or writes it.

#[async_trait]
impl Secret::Provider::SecretProviderTrait for MountainEnvironment {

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
	) -> Result<Option<String>, Error_Common::ErrorCommon> {
		EnsureKeyringStore::Fn();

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

		let ServiceName = GetKeyringServiceName::Fn(self, &ExtensionIdentifier);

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
				RecordSecretKey::Fn(self, &ExtensionIdentifier, &Key);

				Ok(Some(Password))
			},

			Err(KeyringError::NoEntry) => Ok(None),

			Err(Error) => {
				Err(Error_Common::ErrorCommon::SecretsAccess {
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
	) -> Result<(), Error_Common::ErrorCommon> {
		EnsureKeyringStore::Fn();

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

		let ServiceName = GetKeyringServiceName::Fn(self, &ExtensionIdentifier);

		let Entry = M!(Take_Keyring(
			Entry::new(&ServiceName, &Key),

			e,

			Key,

			"warn: [SecretProvider] Keyring unavailable for key '{}', cannot \
			 store",
			return Ok(())
		));

		Entry.set_password(&Value).map_err(|Error| {
			Error_Common::ErrorCommon::SecretsAccess {
				Key:Key.clone(),
				Reason:Error.to_string(),
			}
		})?;

		RecordSecretKey::Fn(self, &ExtensionIdentifier, &Key);

		NotifySecretChanged::Fn(&ExtensionIdentifier, &Key).await;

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
	) -> Result<(), Error_Common::ErrorCommon> {
		EnsureKeyringStore::Fn();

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

		let ServiceName = GetKeyringServiceName::Fn(self, &ExtensionIdentifier);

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
				ForgetSecretKey::Fn(self, &ExtensionIdentifier, &Key);

				NotifySecretChanged::Fn(&ExtensionIdentifier, &Key).await;

				Ok(())
			},

			Err(Error) => {
				Err(Error_Common::ErrorCommon::SecretsAccess {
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
	) -> Result<Vec<String>, Error_Common::ErrorCommon> {
		let Keys:Vec<String> = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.SecretKeys
			.Get(&ExtensionIdentifier)
			.and_then(|Entry| {
				Entry.get("keys").and_then(|Keys| Keys.as_array()).map(
					|Array| {
						Array
							.iter()
							.filter_map(|Key| Key.as_str().map(str::to_string))
							.collect()
					},
				)
			})
			.unwrap_or_default();

		let Persisted:Vec<String> = Load_Key_Index::Fn()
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
	) -> Result<(), Error_Common::ErrorCommon> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"secret.onDidChangeSecret",

			ListenerHandle,
		);

		Ok(())
	}
}

/// NotifySecretChanged.
pub mod NotifySecretChanged;

/// GetKeyringServiceName.
pub mod GetKeyringServiceName;

/// RecordSecretKey.
pub mod RecordSecretKey;

/// ForgetSecretKey.
pub mod ForgetSecretKey;

/// Keys_Path.
pub mod Keys_Path;

/// Load_Key_Index.
pub mod Load_Key_Index;

/// Persist_Key.
pub mod Persist_Key;

/// Selects the platform keyring default store on first secret use.
pub mod EnsureKeyringStore;

/// First-use keyring owner tests.
#[cfg(test)]
mod Test;

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::SecretProviderTrait as _,
};

use async_trait::async_trait;

use keyring_core::{Entry, Error as KeyringError};

use serde_json::{Value, json};

use super::super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;
