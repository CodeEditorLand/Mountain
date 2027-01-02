//! # LibraryMountain::Environment::Language::SecretProvider::Persist_Key: records or forgets one key name in the persisted key index
//!
//! Records or forgets one key name in the persisted key index in one atomic
//! load-modify-write transaction on the shared `Hosted::Persistence::Store`
//! (`secret-index` schema). The store's per-path gate serializes concurrent
//! index writers, so no module-local lock is needed; a failure is logged and
//! never replaces the persisted index with an empty object.

/// Records or forgets one key name in the persisted key index.
pub(crate) fn Fn(ExtensionIdentifier: &str, Key: &str, Present: bool) {
	let Target = Keys_Path();

	let Store = match Hosted::Persistence::Store::Store::Open(
		&Target,
		Hosted::Persistence::Options::Options::New(Keys_Schema),
	) {
		Ok(Store) => Store,

		Err(Error) => {
			dev_log!(
				"storage-verbose",
				"warn: [SecretProvider] failed to open key index {}: {}",
				Target.display(),
				Error
			);

			return;
		},
	};

	if let Err(Error) = Store.Modify(|Entries| {
		let mut Map_Entries: serde_json::Map<String, Value> =
			std::mem::take(&mut *Entries).into_iter().collect();

		if let Some(Array) = Map_Entries
			.entry(ExtensionIdentifier.to_string())
			.or_insert_with(|| json!({ "keys": [] }))
			.get_mut("keys")
			.and_then(|Keys| Keys.as_array_mut())
		{
			if Present {
				if !Array.iter().any(|Existing| Existing.as_str() == Some(Key))
				{
					Array.push(json!(Key));
				}
			} else {
				Array.retain(|Existing| Existing.as_str() != Some(Key));
			}
		}

		*Entries = Map_Entries.into_iter().collect();

		((), true)
	}) {
		dev_log!(
			"storage-verbose",
			"warn: [SecretProvider] failed to write {}: {}",
			Target.display(),
			Error
		);
	}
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
	Keys_Path::{Fn as Keys_Path, Schema as Keys_Schema},
};
use crate::dev_log;
