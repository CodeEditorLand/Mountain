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

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::Trait as _,
};

use async_trait::async_trait;

use keyring_core::{Entry, Error as KeyringError};

use super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;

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
			Ok(Password) => Ok(Some(Password)),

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
			Error_Common::Enum::SecretsAccess { Key, Reason:Error.to_string() }
		})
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
			Ok(_) | Err(KeyringError::NoEntry) => Ok(()),

			Err(Error) => {
				Err(Error_Common::Enum::SecretsAccess {
					Key,
					Reason:Error.to_string(),
				})
			},
		}
	}
}
