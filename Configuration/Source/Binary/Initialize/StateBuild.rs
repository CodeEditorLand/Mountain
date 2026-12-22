//! # LibraryMountain::Binary::Initialize::StateBuild: application state construction
//!
//! ## Contract
//!
//! - `Build(<Environment>) -> Result<ApplicationState, String>`: builds state
//!   with `StateBuildConfig::default()`.
//! - `BuildWithConfig(<Environment>, <Config>) -> Result<ApplicationState,
//!   String>`: optionally validates capabilities, creates
//!   `ApplicationState::default()` and emits `Telemetry` spans when that
//!   feature is enabled.
//! - `BuildMinimal(<Handle>) -> Result<ApplicationState, String>` (test or
//!   `Test` feature only): returns default state and ignores the handle.
//!
//! ## Limits
//!
//! - Strict-mode validation never fails: `ValidateCapabilities` logs probe
//!   failures and returns `Ok(())` on every path, so the `Err` arm in
//!   `BuildWithConfig` is unreachable.
//! - `StateBuildConfig::enable_snapshots` is not read by `BuildWithConfig`.
//! - `Cohesive mechanism:` `Build`, `BuildWithConfig`, `BuildMinimal`,
//!   `StateBuildConfig` and `ValidateCapabilities` share the state-build
//!   contract.

use std::sync::Arc;

use tauri::Manager;

// ============ Feature Flags ============
use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};

/// Configuration controlling how `BuildWithConfig` constructs application
/// state.
#[derive(Debug)]
pub struct StateBuildConfig {

	/// Run `ValidateCapabilities` before building state.
	pub strict_validation:bool,

	/// Unused by `BuildWithConfig`; reserved on the config surface.
	pub enable_snapshots:bool,

	/// Log the build configuration through `dev_log!`.
	pub verbose_logging:bool,
}

impl Default for StateBuildConfig {

	fn default() -> Self {
		Self {
			enable_snapshots:false,

			#[cfg(feature = "Debug")]
			strict_validation:true,

			#[cfg(not(feature = "Debug"))]
			strict_validation:false,

			#[cfg(feature = "Debug")]
			verbose_logging:true,

			#[cfg(not(feature = "Debug"))]
			verbose_logging:false,
		}
	}
}

/// Build application state from the environment using
/// `StateBuildConfig::default()`.
///
/// # Errors
///
/// Returns `Err` if strict capability validation fails (currently unreachable;
/// see `ValidateCapabilities`).
pub fn Build(
	Environment:MountainEnvironment,
) -> Result<ApplicationState, String> {

	BuildWithConfig(Environment, StateBuildConfig::default())
}

/// Build application state with an explicit configuration.
///
/// Optionally validates capabilities, creates `ApplicationState::default()` and
/// emits a `Telemetry` span when the `Telemetry` feature is enabled.
///
/// # Errors
///
/// Returns `Err("Capability validation failed: ...")` when strict validation
/// returns an error (currently unreachable).
pub fn BuildWithConfig(
	Environment:MountainEnvironment,

	config:StateBuildConfig,
) -> Result<ApplicationState, String> {

	#[cfg(feature = "Telemetry")]
	let BuildStart = crate::Diagnostics::NowNano();

	#[cfg(feature = "Telemetry")]
	let mut Validation = "none";

	dev_log!("lifecycle", "[StateBuild] Initializing application state");

	if config.verbose_logging {
		dev_log!("lifecycle", "[StateBuild] Config: {:?}", config);
	}

	// Validate required capabilities if strict mode enabled
	if config.strict_validation {
		#[cfg(feature = "Telemetry")]
		{
			Validation = "strict";
		}

		match ValidateCapabilities(&Environment) {
			Err(err) => {
				dev_log!(
					"lifecycle",

					"error: [StateBuild] Capability validation failed: {}",

					err
				);

				crate::otel_event!(
					"lifecycle:state:build:error",

					&[
						("lifecycle.phase", "state_build"),

						("error", err.as_str())
					]
				);

				return Err(format!("Capability validation failed: {}", err));
			},

			Ok(_) => {},
		}

		dev_log!(
			"lifecycle",

			"[StateBuild] All required capabilities validated"
		);
	}

	// Create state with injected capabilities
	let state = ApplicationState::default();

	crate::otel_event!(
		"lifecycle:state:initialized",

		&[("lifecycle.phase", "state_build")]
	);

	crate::otel_span!(
		"lifecycle:state:build",

		BuildStart,

		&[("lifecycle.phase", "state_build"), ("validation", Validation)]
	);

	dev_log!(
		"lifecycle",

		"[StateBuild] Application state initialized successfully"
	);

	Ok(state)
}

/// Validate required capabilities are available.
///
/// Checks are best-effort: failures emit warnings but never propagate an
/// error to the caller, so a restricted sandbox or a permissions issue does
/// not prevent the application from starting. Always returns `Ok(())`.
fn ValidateCapabilities(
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

/// Create minimal state for testing (reduced requirements).
///
/// Ignores `_app_handle` and returns `ApplicationState::default()`; available
/// only under `cfg(test)` or the `Test` feature.
#[cfg(any(test, feature = "Test"))]
pub fn BuildMinimal<Handle>(
	_app_handle:Handle,
) -> Result<ApplicationState, String> {

	dev_log!("lifecycle", "[StateBuild] Creating minimal test state");

	// Create minimal ApplicationState for tests (no environment needed)
	// The environment is created later in the actual application lifecycle

	Ok(ApplicationState::default())
}

/// Tests for `BuildMinimal` default-state behaviour.
#[cfg(test)]
mod Test {
	use super::*;

	// `BuildMinimal` deliberately ignores its handle: the minimal state is
	// the default state and needs no Tauri runtime. Passing a unit value here
	// exercises that contract without an integration-test AppHandle.
	/// Proves `BuildMinimal(())` yields the default workspace identifier and no
	/// workspace memento path.
	#[test]
	fn test_state_build() {
		let state = BuildMinimal(()).expect("minimal state should build");

		assert_eq!(
			state
				.GetWorkSpaceIdentifier()
				.expect("workspace identifier resolves"),

			"NO_WORKSPACE"
		);

		assert!(state.WorkSpaceMementoPath.lock().is_none());
	}

	/// Proves `BuildMinimal(0_u8)` yields an empty global memento path and the
	/// default workspace identifier.
	#[test]
	fn test_state_build_minimal() {
		let state = BuildMinimal(0_u8).expect("minimal state should build");

		assert!(state.GlobalMementoPath.lock().as_os_str().is_empty());

		assert_eq!(
			state
				.GetWorkSpaceIdentifier()
				.expect("workspace identifier resolves"),

			"NO_WORKSPACE"
		);
	}
}
