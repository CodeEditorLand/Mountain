//! # LibraryMountain::Environment::Language::SecretProvider::RecordSecretKey: records `Key` as known for `ExtensionIdentifier` in the session key registry

/// Records `Key` as known for `ExtensionIdentifier` in the session key
/// registry. The OS keyring has no enumeration API, so this registry is the
/// host's view of the keys read or written during the current process
/// lifetime.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	ExtensionIdentifier: &str,

	Key: &str,
) {
	let Registry =
		&Environment.ApplicationState.Feature.MainThread.Services.SecretKeys;

	if !Registry.Contains(ExtensionIdentifier) {
		let _ = crate::MainThreadWriteSync!(
			Registry,
			Insert(ExtensionIdentifier.to_string(), json!({ "keys": [] }))
		);
	}

	// The detached reactor command closure must own its captures; keep the
	// borrowed `Key` for `Persist_Key` below.
	let KeyForUpdate = Key.to_string();

	let _ = crate::MainThreadWriteSync!(
		Registry,
		UpdateEntry(ExtensionIdentifier, move |Entry| {
			if let Some(Array) = Entry
				.entry("keys".to_string())
				.or_insert_with(|| json!([]))
				.as_array_mut()
			{
				if !Array.iter().any(|Existing| {
					Existing.as_str() == Some(KeyForUpdate.as_str())
				}) {
					Array.push(json!(KeyForUpdate));
				}
			}
		})
	);

	Persist_Key::Fn(ExtensionIdentifier, Key, true);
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
