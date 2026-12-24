//! # LibraryMountain::Environment::Language::SecretProvider::RecordSecretKey: fn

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

/// Records `Key` as known for `ExtensionIdentifier` in the session key
/// registry. The OS keyring has no enumeration API, so this registry is the
/// host's view of the keys read or written during the current process
/// lifetime.
pub(super) fn Fn(
	Environment:&MountainEnvironment,

	ExtensionIdentifier:&str,

	Key:&str,
) {
	let Registry =
		&Environment.ApplicationState.Feature.MainThread.Services.SecretKeys;

	if !Registry.Contains(ExtensionIdentifier) {
		let _ = Registry
			.Insert(ExtensionIdentifier.to_string(), json!({ "keys": [] }));
	}

	let _ = Registry.UpdateEntry(ExtensionIdentifier, |Entry| {
		let Keys = Entry.entry("keys".to_string()).or_insert_with(|| json!([]));

		if let Some(Array) = Keys.as_array_mut() {
			if !Array.iter().any(|Existing| Existing.as_str() == Some(Key)) {
				Array.push(json!(Key));
			}
		}
	});

	Persist_Key::Fn(ExtensionIdentifier, Key, true);
}
