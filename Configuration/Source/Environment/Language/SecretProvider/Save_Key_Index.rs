//! # LibraryMountain::Environment::Language::SecretProvider::Save_Key_Index: fn

/// Writes the persisted key index atomically, best-effort.
pub(crate) fn Fn(Entries:&serde_json::Map<String, Value>) {

	let Target = Keys_Path::Fn();

	if let Some(Parent) = Target.parent() {
		let _ = std::fs::create_dir_all(Parent);
	}

	let Text = serde_json::to_string_pretty(&Value::Object(Entries.clone()))
		.unwrap_or_else(|_| "{}".to_string());

	let Temp = Target.with_extension("json.tmp");

	if std::fs::write(&Temp, &Text).is_err() {
		let _ = std::fs::write(&Target, &Text);

		return;
	}

	if std::fs::rename(&Temp, &Target).is_err() {
		let _ = std::fs::remove_file(&Target);

		if std::fs::rename(&Temp, &Target).is_err() {
			let _ = std::fs::remove_file(&Temp);

			let _ = std::fs::write(&Target, &Text);
		}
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
