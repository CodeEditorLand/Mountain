//! # LibraryMountain::Environment::Language::SecretProvider::Load_Key_Index: fn

/// Reads the persisted key index; a missing or malformed file is empty.
pub(crate) fn Fn() -> serde_json::Map<String, Value> {

	match std::fs::read_to_string(Keys_Path::Fn()) {
		Ok(Text) => {
			match serde_json::from_str::<Value>(&Text) {
				Ok(Value::Object(Entries)) => Entries,

				_ => serde_json::Map::new(),
			}
		},

		Err(_) => serde_json::Map::new(),
	}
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
	Keys_Path,
};

use crate::dev_log;
