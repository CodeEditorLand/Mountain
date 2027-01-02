//! # LibraryMountain::Environment::Language::SecretProvider::Load_Key_Index: reads the persisted key index; a missing or malformed file is empty
//!
//! Loads the persisted secret-key index through the shared
//! `Hosted::Persistence::Store` owner (`secret-index` schema). A missing,
//! malformed or legacy bare-map file is handled by the owner: legacy maps
//! migrate on read, and a malformed file is backed up before this binding
//! returns an empty index.

/// Reads the persisted key index; a missing or malformed file is empty.
pub(crate) fn Fn() -> serde_json::Map<String, Value> {
	let Store = match Hosted::Persistence::Store::Store::Open(
		Keys_Path(),
		Hosted::Persistence::Options::Options::New(Keys_Schema),
	) {
		Ok(Store) => Store,

		Err(_) => {
			return serde_json::Map::new();
		},
	};

	match Store.Load() {
		Ok(Loaded) => Loaded.Record.Entries.into_iter().collect(),

		Err(_) => serde_json::Map::new(),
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
