//! # Mountain::IPC::WindServiceHandlers::ManagedSettings::FileGetRaw
//!
//! ## What this is
//!
//! Wire method `fileManagedSettings:getRawManagedSettings`: reads the
//! platform's well-known `managed-settings.json` (path from `Paths`), refuses
//! anything larger than the 1 MB cap, and parses it as a JSON object.
//!
//! ## What it refuses
//!
//! - A missing, oversized, unreadable or non-JSON file: `{}` (never an error,
//!   matching the workbench's `FileManagedSettingsService`, which treats every
//!   read failure as "no managed settings").

use serde_json::{Value, json};

use super::{Normalize, Paths};
use crate::dev_log;

pub async fn Fn() -> Result<Value, String> {
	let At = Paths::ManagedFile();

	let Metadata = match std::fs::metadata(&At) {
		Ok(Metadata) => Metadata,

		Err(_) => return Ok(json!({})),
	};

	if !Metadata.is_file() {
		return Ok(json!({}));
	}

	if Metadata.len() > Paths::MaxSize {
		dev_log!(
			"managedSettings",

			"warn: [FileManagedSettings] {} exceeds {} bytes - ignored",

			At.display(),

			Paths::MaxSize
		);

		return Ok(json!({}));
	}

	let Bytes = match std::fs::read(&At) {
		Ok(Bytes) => Bytes,

		Err(Error) => {
			dev_log!(
				"managedSettings",

				"warn: [FileManagedSettings] read {} failed: {}",

				At.display(),

				Error
			);

			return Ok(json!({}));
		},
	};

	match serde_json::from_slice::<Value>(&Bytes) {
		Ok(Parsed) => Ok(Normalize::Raw(&Parsed)),

		Err(Error) => {
			dev_log!(
				"managedSettings",

				"warn: [FileManagedSettings] {} is not JSON: {}",

				At.display(),

				Error
			);

			Ok(json!({}))
		},
	}
}
