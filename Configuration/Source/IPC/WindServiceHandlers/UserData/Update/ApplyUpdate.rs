//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::ApplyUpdate: verify and open the installer
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String>`: handles
//!   wire method `update:applyUpdate`.
//! - With `AirIntegration` compiled and a healthy Air updates daemon attached
//!   to the runtime environment, selects the cached installer through
//!   `Select_Installer` (verification and newer-than-running check) and hands
//!   it to the Air `ApplyUpdate` RPC, returning `{ applied: true, packagePath
//!   }` when the daemon accepts it.
//! - Native path: selects the highest-version installer in
//!   `~/.fiddee/cache/updates/` (newest modification time breaks ties), refuses
//!   one whose parsed version is not newer than the running build, verifies it
//!   and opens it with the platform opener, returning `{ applied: true,
//!   packagePath }`.
//! - `MUST NOT` open a path outside the update cache: returns `"update: <path>
//!   is outside the update cache"` (mechanism: `Is_Cached`/`Verify_Installer`
//!   + `if`/`Result`).
//! - Refuses an empty cache with an `Err` naming `Cache_Directory()`
//!   (mechanism: `Option::ok_or_else`), an empty/non-file package, a failed
//!   optional `<name>.sha256` sidecar check, a failed platform code signature
//!   check (Authenticode, Gatekeeper/pkgutil, or Linux detached `.asc`/`.sig`),
//!   a non-newer version, an Air apply refusal and an opener failure with error
//!   strings (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the install; the platform installer closes the running
//!   app. Verification is cache containment, a non-empty file, an optional
//!   `.sha256` sidecar and the platform code signature through
//!   `Common::Domain::PlatformSignature::Verify::Fn`.
//! - Version selection is parsed from the installer file name; a name with no
//!   dotted version falls back to modification-time ordering and is not
//!   rejected for being non-newer.
//! - On the Air path the daemon owns the apply step (it verifies the package
//!   again and triggers shutdown); this handler only selects and forwards.
//!
//! Because: the opener is detached so the handler can answer `{ applied: true
//! }` before the app is replaced.

/// Verifies and opens the selected cached installer, emitting one
/// `update:apply` OTel span around the work.
///
/// # Errors
///
/// Returns `Err(String)` when the cache holds no installer, the selected
/// installer is not newer, verification fails, the Air daemon refuses the
/// apply, or the platform opener rejects it.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	#[cfg(feature = "Telemetry")]
	let Started = crate::Diagnostics::NowNano::Fn();

	let Result = Run(RunTime).await;

	crate::otel_span!(
		Common::Generated::TelemetrySchema::Event::UpdateApply.ID(),
		Started,
		&[(
			Common::Generated::TelemetrySchema::OTelAttributes::UpdateStage,
			"apply"
		)]
	);

	Result
}

async fn Run(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	#[cfg(feature = "AirIntegration")]
	{
		if let Some(mut Client) = super::Shared::Air::Client(&RunTime).await {
			let (Path, Version) =
				super::Shared::Installer::Select_Installer::Fn()?;

			let Version = Version.unwrap_or_else(Current_Version);

			super::Shared::Air::Apply(&mut Client, &Version, &Path).await?;

			return Ok(json!({
				"applied": true,
				"packagePath": Path.to_string_lossy(),
			}));
		}
	}

	#[cfg(not(feature = "AirIntegration"))]
	let _ = &RunTime;

	Ok(json!({
		"applied": true,
		"packagePath": Open_Installer()?.to_string_lossy(),
	}))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
use super::Shared::{
	Contract::Current_Version::Fn as Current_Version,
	Installer::Open_Installer::Fn as Open_Installer,
};
