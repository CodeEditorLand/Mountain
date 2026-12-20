//! # Mountain::Environment::SecretProvider: `Secret::Provider::Trait` over the OS keyring
//!
//! ## Contract
//!
//! - `GetSecret(<ExtensionId>, <Key>) -> Result<Option<String>,
//!   Error_Common::Enum>`: reads the keyring entry under service
//!   `<app>.<ExtensionId>` and key `<Key>`; `NoEntry` returns `Ok(None)`.
//! - `StoreSecret(<ExtensionId>, <Key>, <Value>) -> Result<(),
//!   Error_Common::Enum>`: writes the password to that entry.
//! - `DeleteSecret(<ExtensionId>, <Key>) -> Result<(), Error_Common::Enum>`:
//!   deletes the credential; `NoEntry` is treated as success.
//! - `MUST NOT` log secret values: only the extension identifier and key are
//!   logged (mechanism: the `dev_log!` call sites).
//! - Refuses keyring read/write failures with `SecretsAccess { Key, Reason }`
//!   (mechanism: `Result`); a keyring entry that cannot be opened logs a
//!   warning and returns `Ok(None)` for reads and `Ok(())` for writes/deletes.
//! - `MUST` use the local keyring even with `AirIntegration`: the Air branch is
//!   guarded by `IsAirAvailable`, which always returns `false` because Air
//!   exposes no secret RPCs.
//!
//! ## Limits
//!
//! - `GetSecretFromAir`, `StoreSecretToAir` and `DeleteSecretFromAir` return
//!   `FeatureNotAvailable` and are unreachable while `IsAirAvailable` is
//!   `false`.
//! - Does not validate `ExtensionIdentifier` or `Key` beyond what
//!   `keyring_core::Entry::new` rejects; a rejected entry is treated as
//!   unavailable, not as an error.
//! - The service name uses the Tauri package name, so entries are scoped to
//!   that package name.

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::Trait as _,
};
use async_trait::async_trait;
use keyring_core::{Entry, Error as KeyringError};
// Air client type, compiled only with the `AirIntegration` feature.
#[cfg(feature = "AirIntegration")]
use Air::Vine::Generated::air::air_service_client::AirServiceClient;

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

/// Checks whether the Air service can serve secret operations.
///
/// Always returns `false`: the Air service definition exposes no `GetSecret`,
/// `StoreSecret` or `DeleteSecret` RPCs, so callers fall back to the local OS
/// keyring. Logs a warning on each call.
#[cfg(feature = "AirIntegration")]
async fn IsAirAvailable(
	_AirClient:&AirServiceClient<tonic::transport::Channel>,
) -> bool {
	dev_log!(
		"storage",
		"warn: [SecretProvider] Air service has no secret RPCs; using the \
		 local keyring"
	);

	false
}

#[async_trait]
impl Secret::Provider::Trait for MountainEnvironment {
	/// Retrieves a secret from the OS keychain.
	///
	/// Returns `Ok(None)` when the entry does not exist. With `AirIntegration`
	/// the Air client is consulted through `IsAirAvailable`, which always
	/// reports unavailable, so the local keyring is used.
	///
	/// # Errors
	///
	/// Returns `SecretsAccess` when the keyring reports an error other than
	/// `NoEntry`.
	#[cfg_attr(not(feature = "AirIntegration"), allow(unused_mut))]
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

		#[cfg(feature = "AirIntegration")]
		{
			match &self.AirClient {
				Some(AirClient) => {
					if IsAirAvailable(AirClient).await {
						dev_log!(
							"storage-verbose",
							"[SecretProvider] Delegating GetSecret to Air \
							 service for key: '{}'",
							Key
						);

						return GetSecretFromAir(
							AirClient,
							ExtensionIdentifier.clone(),
							Key,
						)
						.await;
					} else {
						dev_log!(
							"storage",
							"warn: [SecretProvider] Air client unavailable, \
							 falling back to local keyring for key: '{}'",
							Key
						);
					}
				},

				None => {},
			}
		}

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
	/// With `AirIntegration` the Air client is consulted through
	/// `IsAirAvailable`, which always reports unavailable, so the local
	/// keyring is used.
	///
	/// # Errors
	///
	/// Returns `SecretsAccess` when the keyring refuses the write.
	#[cfg_attr(not(feature = "AirIntegration"), allow(unused_mut))]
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

		#[cfg(feature = "AirIntegration")]
		{
			match &self.AirClient {
				Some(AirClient) => {
					if IsAirAvailable(AirClient).await {
						dev_log!(
							"storage-verbose",
							"[SecretProvider] Delegating StoreSecret to Air \
							 service for key: '{}'",
							Key
						);

						return StoreSecretToAir(
							AirClient,
							ExtensionIdentifier.clone(),
							Key,
							Value,
						)
						.await;
					} else {
						dev_log!(
							"storage",
							"warn: [SecretProvider] Air client unavailable, \
							 falling back to local keyring for key: '{}'",
							Key
						);
					}
				},

				None => {},
			}
		}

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
	/// Idempotent: removing a non-existent entry is treated as success. With
	/// `AirIntegration` the Air client is consulted through `IsAirAvailable`,
	/// which always reports unavailable, so the local keyring is used.
	///
	/// # Errors
	///
	/// Returns `SecretsAccess` when the keyring reports an error other than
	/// `NoEntry`.
	#[cfg_attr(not(feature = "AirIntegration"), allow(unused_mut))]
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

		#[cfg(feature = "AirIntegration")]
		{
			match &self.AirClient {
				Some(AirClient) => {
					if IsAirAvailable(AirClient).await {
						dev_log!(
							"storage-verbose",
							"[SecretProvider] Delegating DeleteSecret to Air \
							 service for key: '{}'",
							Key
						);

						return DeleteSecretFromAir(
							AirClient,
							ExtensionIdentifier.clone(),
							Key,
						)
						.await;
					} else {
						dev_log!(
							"storage",
							"warn: [SecretProvider] Air client unavailable, \
							 falling back to local keyring for key: '{}'",
							Key
						);
					}
				},

				None => {},
			}
		}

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

// ============================================================================
// Air Integration Functions
// ============================================================================

/// Air stub: reports that the remote secret fetch is unavailable.
///
/// The `AirService` contract exposes no secret-fetch RPC, so this helper
/// cannot reach a remote store. It logs a warning naming the missing
/// capability and returns [`Error::Common::Enum::FeatureNotAvailable`], which
/// callers can distinguish from `Ok(None)` ("no secret").
///
/// # Errors
///
/// Always returns `FeatureNotAvailable` for `AirService.GetSecret`.
#[cfg(feature = "AirIntegration")]
async fn GetSecretFromAir(
	_AirClient:&AirServiceClient<tonic::transport::Channel>,

	ExtensionIdentifier:String,

	Key:String,
) -> Result<Option<String>, Error_Common::Enum> {
	dev_log!(
		"storage",
		"[SecretProvider] Fetching secret from Air: ext='{}', key='{}'",
		ExtensionIdentifier,
		Key
	);

	dev_log!(
		"storage",
		"warn: [SecretProvider] GetSecretFromAir unavailable: AirService has \
		 no GetSecret RPC; using the local keyring"
	);

	Err(Error_Common::Enum::FeatureNotAvailable {
		FeatureName:"AirService.GetSecret".to_string(),
	})
}

/// Air stub: reports that the remote secret store is unavailable.
///
/// The `AirService` contract exposes no secret-store RPC, so this helper
/// cannot reach a remote store. It logs a warning naming the missing
/// capability and returns [`Error::Common::Enum::FeatureNotAvailable`], which
/// callers can distinguish from a successful local write.
///
/// # Errors
///
/// Always returns `FeatureNotAvailable` for `AirService.StoreSecret`.
#[cfg(feature = "AirIntegration")]
async fn StoreSecretToAir(
	_AirClient:&AirServiceClient<tonic::transport::Channel>,

	ExtensionIdentifier:String,

	Key:String,

	_Value:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"storage",
		"[SecretProvider] Storing secret in Air: ext='{}', key='{}'",
		ExtensionIdentifier,
		Key
	);

	dev_log!(
		"storage",
		"warn: [SecretProvider] StoreSecretToAir unavailable: AirService has \
		 no StoreSecret RPC; using the local keyring"
	);

	Err(Error_Common::Enum::FeatureNotAvailable {
		FeatureName:"AirService.StoreSecret".to_string(),
	})
}

/// Air stub: reports that the remote secret delete is unavailable.
///
/// The `AirService` contract exposes no secret-delete RPC, so this helper
/// cannot reach a remote store. It logs a warning naming the missing
/// capability and returns [`Error::Common::Enum::FeatureNotAvailable`], which
/// callers can distinguish from a successful idempotent local delete.
///
/// # Errors
///
/// Always returns `FeatureNotAvailable` for `AirService.DeleteSecret`.
#[cfg(feature = "AirIntegration")]
async fn DeleteSecretFromAir(
	_AirClient:&AirServiceClient<tonic::transport::Channel>,

	ExtensionIdentifier:String,

	Key:String,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"storage",
		"[SecretProvider] Deleting secret from Air: ext='{}', key='{}'",
		ExtensionIdentifier,
		Key
	);

	dev_log!(
		"storage",
		"warn: [SecretProvider] DeleteSecretFromAir unavailable: AirService \
		 has no DeleteSecret RPC; using the local keyring"
	);

	Err(Error_Common::Enum::FeatureNotAvailable {
		FeatureName:"AirService.DeleteSecret".to_string(),
	})
}
