//! # LibraryMountain::Environment::Language::SecretProvider::Persist_Key: fn

/// Records or forgets one key name in the persisted key index.
pub(crate) fn Fn(ExtensionIdentifier:&str, Key:&str, Present:bool) {

	let mut Entries = Load_Key_Index::Fn();

	if let Some(Array) = Entries
		.entry(ExtensionIdentifier.to_string())
		.or_insert_with(|| json!({ "keys": [] }))
		.get_mut("keys")
		.and_then(|Keys| Keys.as_array_mut())

	{
		if Present {
			if !Array.iter().any(|Existing| Existing.as_str() == Some(Key)) {
				Array.push(json!(Key));
			}
		} else {
			Array.retain(|Existing| Existing.as_str() != Some(Key));
		}
	}

	Save_Key_Index::Fn(&Entries);
}

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::Trait as _,
};

use async_trait::async_trait;

use keyring_core::{Entry, Error as KeyringError};

use serde_json::{Value, json};

use super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Load_Key_Index,
	Save_Key_Index,
};

use crate::dev_log;
