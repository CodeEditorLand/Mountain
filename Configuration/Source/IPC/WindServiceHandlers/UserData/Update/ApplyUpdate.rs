//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::ApplyUpdate: verify and open the installer
//!
//! ## Contract
//!
//! - `Fn() -> Result<Value, String>`: handles wire method `update:applyUpdate`;
//!   selects the highest-version installer in `~/.fiddee/cache/updates/`
//!   (newest modification time breaks ties), refuses one whose parsed version
//!   is not newer than the running build, verifies it and opens it with the
//!   platform opener, returning `{ applied: true, packagePath }`.
//! - `MUST NOT` open a path outside the update cache: returns `"update: <path>
//!   is outside the update cache"` (mechanism: `Is_Cached`/`Verify_Installer`
//!   + `if`/`Result`).
//! - Refuses an empty cache with an `Err` naming `Cache_Directory()`
//!   (mechanism: `Option::ok_or_else`), an empty/non-file package, a failed
//!   optional `<name>.sha256` sidecar check, a non-newer version and an opener
//!   failure with error strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the install; the platform installer closes the running
//!   app. It verifies cache containment, a non-empty file and an optional
//!   `.sha256` sidecar, not the platform's own signature (the release feed
//!   carries no manifest checksum or signature).
//! - Version selection is parsed from the installer file name; a name with no
//!   dotted version falls back to modification-time ordering and is not
//!   rejected for being non-newer.
//!
//! Because: the opener is detached so the handler can answer `{ applied: true
//! }` before the app is replaced.

/// Verifies and opens the selected cached installer, emitting one
/// `update:apply` OTel span around the work.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer, verification fails, or the platform opener rejects
/// it.
pub async fn Fn() -> Result<Value, String> {

	#[cfg(feature = "Telemetry")]
	let Started = crate::Diagnostics::NowNano::Fn();

	let Result = Run().await;

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::UpdateApply.Id(),

		Started,

		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::UpdateStage,

			"apply"
		)]
	);

	Result
}

async fn Run() -> Result<Value, String> {

	Ok(json!({
		"applied": true,
		"packagePath": Open_Installer()?.to_string_lossy(),
	}))
}

use serde_json::{Value, json};

use super::Shared::Installer::Open_Installer::Fn as Open_Installer;
