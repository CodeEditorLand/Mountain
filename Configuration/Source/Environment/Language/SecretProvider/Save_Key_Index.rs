//! # LibraryMountain::Environment::Language::SecretProvider::Save_Key_Index: fn
//!
//! Writes the persisted secret-key index through the shared
//! `Hosted::Persistence::Store` owner (`secret-index` schema), which owns the
//! versioned envelope, atomic write and corruption-safe ordering. A failure is
//! logged and never replaces the persisted index with an empty object.

/// Writes the persisted key index atomically through `Hosted::Persistence`.
pub(crate) fn Fn(Entries:&serde_json::Map<String, Value>) {
	let Store = match Hosted::Persistence::Store::Store::Open(
		Keys_Path(),
		Hosted::Persistence::Options::Options::New(Keys_Schema),
	) {
		Ok(Store) => Store,

		Err(Error) => {
			dev_log!(
				"storage-verbose",
				"warn: [SecretProvider] failed to open key index {}: {}",
				Keys_Path().display(),
				Error
			);

			return;
		},
	};

	let Ordered:BTreeMap<String, Value> = Entries
		.iter()
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	if let Err(Error) = Store.Save(&Ordered) {
		dev_log!(
			"storage-verbose",
			"warn: [SecretProvider] failed to write {}: {}",
			Keys_Path().display(),
			Error
		);
	}
}

use std::collections::BTreeMap;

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
	Keys_Path::{Fn as Keys_Path, Schema as Keys_Schema},
};
use crate::dev_log;
