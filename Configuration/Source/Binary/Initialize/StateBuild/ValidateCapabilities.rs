//! # LibraryMountain::Binary::Initialize::StateBuild::ValidateCapabilities: capability probe
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Result<(), String>`: checks that the app data
//!   directory is resolvable, creatable and writable via a probe file; every
//!   failure is logged as a warning and returns `Ok(())`.
//! - Also validates the compiled generated Tauri security table
//!   (`Tables::TauriSecurity`: capability identifier, permissions, allowed
//!   commands, CSP directives): non-empty, `ALLOWED_COMMANDS` strictly
//!   ascending (the invariant a binary-search allowlist relies on), and every
//!   CSP directive name non-empty. Then compares the table with the ACL/CSP
//!   Tauri actually embedded for this build via
//!   `Binary/Main/Entry/TauriSecurity::Fn`. Failures and drift are logged as
//!   warnings; this is an in-memory check with no I/O.
//!
//! ## Limits
//!
//! - Always returns `Ok(())`; never blocks startup.

/// Validate required capabilities are available.
///
/// Checks are best-effort: failures emit warnings but never propagate an
/// error to the caller, so a restricted sandbox or a permissions issue does
/// not prevent the application from starting. Always returns `Ok(())`.
pub(super) fn Fn(Environment:&MountainEnvironment) -> Result<(), String> {

	// Generated Tauri ACL/CSP facts compiled into the binary. Validate their
	// shape here so a malformed regeneration is reported instead of silently
	// producing an empty or unsorted capability view. `Tables::TauriSecurity`
	// also carries compile-time non-empty assertions for every profile.
	let Active_Commands =
		crate::Tables::TauriSecurity::Active_Allowed_Commands();

	let Active_Csp = crate::Tables::TauriSecurity::Active_Csp();

	let Tauri_Security_Valid =
		!crate::Tables::TauriSecurity::Active_Capability_Identifier()
			.is_empty()

			&& !crate::Tables::TauriSecurity::Active_Permissions().is_empty()

			&& !Active_Commands.is_empty()

			&& !Active_Csp.is_empty()

			&& Active_Commands.windows(2).all(|Pair| Pair[0] < Pair[1])

			&& Active_Csp.iter().all(|(Name, _)| !Name.is_empty());

	if !Tauri_Security_Valid {
		dev_log!(
			"lifecycle",

			"warn: [StateBuild] Generated Tauri security table failed validation"
		);
	} else {
		dev_log!(
			"lifecycle",

			"[StateBuild] Tauri security table: capability={} permissions={} \
			 commands={} csp_directives={}",
			crate::Tables::TauriSecurity::Active_Capability_Identifier(),

			crate::Tables::TauriSecurity::Active_Permissions().len(),

			Active_Commands.len(),

			Active_Csp.len()
		);
	}

	// Compare the compiled static table with the ACL/CSP Tauri embedded for
	// this build (active feature/profile). Drift is logged, never fatal.
	if let Err(Cause) = crate::Binary::Main::Entry::TauriSecurity::Fn(
		&Environment.ApplicationHandle,
	) {
		dev_log!(
			"lifecycle",

			"warn: [StateBuild] Tauri security drift: {}",

			Cause
		);
	}

	// Verify the app data directory is accessible.

	let DataPath = match crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
		&Environment.ApplicationHandle,
	) {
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

use tauri::Manager;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
