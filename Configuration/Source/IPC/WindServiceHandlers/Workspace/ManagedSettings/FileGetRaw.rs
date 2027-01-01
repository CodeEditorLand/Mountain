//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::FileGetRaw: read raw managed settings
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method
//!   `fileManagedSettings:getRawManagedSettings`; reads the platform's
//!   well-known `managed-settings.json` (path from `Paths`), caps it at
//!   `Paths::MaxSize::Const` (1 MB) and returns the parsed JSON object through
//!   `Normalize::Entry::Raw::Fn`.
//! - Refuses a missing file, non-file path, oversized file, read failure,
//!   invalid JSON and valid non-object JSON by yielding `{}` instead of an
//!   error (mechanism: `match` returning `Ok(json!({}))`).
//!
//! ## Limits
//!
//! - Uses blocking `std::fs` calls on the async task and checks the size before
//!   reading, without re-checking after.
//! - Never returns `Err`; the `Result` is the wire-handler signature.

/// Returns the raw managed-settings object, or `{}` when unavailable.
///
/// # Errors
///
/// Never returns `Err`; every read or parse failure yields `{}`.
pub async fn Fn() -> Result<Value, String> {

	let At = Paths::ManagedFile::Fn();

	let Port = Hosted::File::Port::Local::PortLocal::New();

	let Metadata = match Port.Stat(&At) {
		Ok(Metadata) => Metadata,

		Err(_) => return Ok(json!({})),
	};

	if !Metadata.Is_File() {
		return Ok(json!({}));
	}

	if Metadata.Size > Paths::MaxSize::Const {
		dev_log!(
			"managedSettings",

			"warn: [FileManagedSettings] {} exceeds {} bytes - ignored",

			At.display(),

			Paths::MaxSize::Const
		);

		return Ok(json!({}));
	}

	let Bytes = match Port.Read(&At) {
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
		Ok(Parsed) => Ok(Normalize::Entry::Raw::Fn(&Parsed)),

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

use serde_json::{Value, json};

use Hosted::File::Port::{Local, Provider, Provider::PortProvider as _};

use super::{Normalize, Paths};

use crate::dev_log;
