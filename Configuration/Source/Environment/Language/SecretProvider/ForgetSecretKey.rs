//! # LibraryMountain::Environment::Language::SecretProvider::ForgetSecretKey: fn

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::Trait as _,
};
use async_trait::async_trait;
use keyring_core::{Entry, Error as KeyringError};
use serde_json::{Value, json};
use super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
use super::Persist_Key;

/// Removes `Key` from the session key registry for `ExtensionIdentifier`.
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	ExtensionIdentifier:&str,

	Key:&str,
) {
	let Registry =
		&Environment.ApplicationState.Feature.MainThread.Services.SecretKeys;

	let _ = Registry.UpdateEntry(ExtensionIdentifier, |Entry| {
		if let Some(Array) =
			Entry.get_mut("keys").and_then(|Keys| Keys.as_array_mut())
		{
			Array.retain(|Existing| Existing.as_str() != Some(Key));
		}
	});

	Persist_Key::Fn(ExtensionIdentifier, Key, false);
}
