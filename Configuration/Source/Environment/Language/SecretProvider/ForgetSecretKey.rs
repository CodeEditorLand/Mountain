//! # LibraryMountain::Environment::Language::SecretProvider::ForgetSecretKey: removes `Key` from the session key registry for `ExtensionIdentifier`

/// Removes `Key` from the session key registry for `ExtensionIdentifier`.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	ExtensionIdentifier: &str,

	Key: &str,
) {
	let OwnedKey = Key.to_string();

	let _ =
		(&Environment.ApplicationState.Feature.MainThread.Services.SecretKeys)
			.UpdateEntry(ExtensionIdentifier, move |Entry| {
				if let Some(Array) =
					Entry.get_mut("keys").and_then(|Keys| Keys.as_array_mut())
				{
					Array.retain(|Existing| {
						Existing.as_str() != Some(OwnedKey.as_str())
					});
				}
			});

	Persist_Key::Fn(ExtensionIdentifier, Key, false);
}

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::SecretProviderTrait as _,
};
use async_trait::async_trait;
use keyring_core::{Entry, Error as KeyringError};
use serde_json::{Value, json};

use super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Persist_Key,
};
use crate::dev_log;
