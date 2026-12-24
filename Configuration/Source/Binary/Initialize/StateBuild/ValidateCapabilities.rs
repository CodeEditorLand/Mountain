//! # LibraryMountain::Binary::Initialize::StateBuild::ValidateCapabilities: capability probe
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Result<(), String>`: checks that the app data
//!   directory is resolvable, creatable and writable via a probe file; every
//!   failure is logged as a warning and returns `Ok(())`.
//!
//! ## Limits
//!
//! - Always returns `Ok(())`; never blocks startup.

use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
use tauri::Manager;

/// Validate required capabilities are available.
///
/// Checks are best-effort: failures emit warnings but never propagate an
/// error to the caller, so a restricted sandbox or a permissions issue does
/// not prevent the application from starting. Always returns `Ok(())`.
pub(super) fn Fn(
	Environment:&MountainEnvironment,
) -> Result<(), String> {
	// Verify the app data directory is accessible.

	let DataPath = match Environment.ApplicationHandle.path().app_data_dir() {
		Ok(P) => {
			dev_log!("lifecycle", "[StateBuild] App data dir: {}", P.display());

			P
		},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [StateBuild] app_data_dir() unavailable ({}); skipping \
				 write check",
				Error
			);

			return Ok(());
		},
	};

	// Verify we can create (and remove) a probe file in the data directory.
	// A missing directory is created on-demand; a permissions failure is
	// logged as a warning without aborting startup.
	match std::fs::create_dir_all(&DataPath) {
		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [StateBuild] Cannot create app data dir {}: {}",
				DataPath.display(),
				Error
			);

			return Ok(());
		},

		Ok(_) => {},
	}

	let ProbeFile = DataPath.join(".mountain_capability_probe");

	match std::fs::write(&ProbeFile, b"probe") {
		Ok(()) => {
			let _ = std::fs::remove_file(&ProbeFile);

			dev_log!(
				"lifecycle",
				"[StateBuild] App data dir write check passed."
			);
		},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [StateBuild] App data dir write check failed ({}): {}; \
				 continuing in read-only mode",
				ProbeFile.display(),
				Error
			);
		},
	}

	Ok(())
}
