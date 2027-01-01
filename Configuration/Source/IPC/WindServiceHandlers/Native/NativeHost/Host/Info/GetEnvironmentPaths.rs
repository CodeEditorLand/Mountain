//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetEnvironmentPaths: boot path bundle
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>) ->
//!   Result<Value, String>`: resolves the one typed
//!   `Common::EnvironmentDescriptor::Schema::EnvironmentDescriptorSchema`
//!   (`LandEnvironmentDescriptor`) through `EnvironmentDescriptor::Resolve::Fn`
//!   with the runtime extension scan paths and serializes it: `schema`
//!   (`Land.EnvironmentDescriptor/1`), `userDataDir`, `logsPath`
//!   (`<userDataDir>/logs/<SessionTimestamp>`), `homeDir`, `tmpDir`,
//!   `builtinExtensionsPath` (first existing non-user extension scan path,
//!   lossy string), `extensionsPath` (effective user extension root resolved by
//!   `UserExtensionDirectory`: CLI `--extensions-dir` > `Lodge` >
//!   `<FiddeeRoot>/extensions`, lossy string) and `devLog` (`Trace` env value,
//!   owned by `Common::Probe::Diagnostics::Trace::Variable_Trace::Const`, or
//!   `null`). `<logsPath>/window1` is created by the resolver before returning.
//! - `MUST` propagate `app_data_dir` and `home_dir` resolver failures as `Err`
//!   rather than returning empty paths (mechanism: `Result` via `?`).
//! - `MUST` derive `logsPath` from `DevLog::SessionTimestamp` so
//!   `Mountain.dev.log` and VS Code's log directory share one session path.
//! - Refuses an unresolved or user-only extension scan path when ... returns
//!   `""` for `builtinExtensionsPath`.
//! - Refuses a `create_dir_all` failure when ... ignored, paths still returned
//!   (mechanism: `let _`).
//! - `MUST` keep this handler a thin serializer over the typed descriptor; the
//!   path policy lives only in `EnvironmentDescriptor::Resolve` (shared with
//!   `ConstructExtensionHostInitializationData`).
//!
//! ## Limits
//!
//! - Does not verify that `<logsPath>/window1` was created.
//! - `builtinExtensionsPath` is not created or validated beyond `is_dir`.
//! - `devLog` reads the `Trace` environment variable at call time.
//! - Always `Ok` except the two path-resolver failures or a serialization
//!   failure.

/// Returns the resolved boot paths and creates the session log directory.
///
/// # Errors
///
/// Returns `Err` when `app_data_dir` or `home_dir` cannot be resolved, or when
/// the typed descriptor cannot be serialized.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	RunTime: std::sync::Arc<
		crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime,
	>,
) -> Result<Value, String> {
	let ScanPaths: Vec<std::path::PathBuf> = RunTime
		.Environment
		.ApplicationState
		.Extension
		.Registry
		.GetExtensionScanPaths();

	let Descriptor = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Resolve::Fn(
		&ApplicationHandle,

		&ScanPaths,
	)?;

	dev_log!(
		"config",
		"getEnvironmentPaths: userDataDir={} logsPath={} homeDir={}",
		Descriptor.user_data_dir,
		Descriptor.logs_path,
		Descriptor.home_dir
	);

	serde_json::to_value(&Descriptor).map_err(|Error| {
		format!("nativeHost:getEnvironmentPaths serialize failed: {Error}")
	})
}

use serde_json::Value;
use tauri::AppHandle;
