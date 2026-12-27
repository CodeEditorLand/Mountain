//! # LibraryMountain::Environment::Language::SecretProvider::Save_Key_Index: fn

/// Writes the persisted key index atomically; a failure is logged and never
/// replaces the persisted index with an empty object.
pub(crate) fn Fn(Entries:&serde_json::Map<String, Value>) {
	let Target = Keys_Path::Fn();

	let Text =
		match serde_json::to_string_pretty(&Value::Object(Entries.clone())) {
			Ok(Text) => Text,

			Err(Error) => {
				dev_log!(
					"storage-verbose",
					"warn: [SecretProvider] failed to serialize {}: {}",
					Target.display(),
					Error
				);

				return;
			},
		};

	if let Err(Error) = Hosted::File::WriteAtomic::Fn(&Target, &Text) {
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
