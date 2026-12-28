//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetEnvironmentPaths: boot path bundle
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, RunTime: Arc<ApplicationRunTime>) ->
//!   Result<Value, String>`: returns `userDataDir`, `logsPath`
//!   (`<userDataDir>/logs/<SessionTimestamp>`), `homeDir`, `tmpDir`,
//!   `builtinExtensionsPath` (first existing non-user extension scan path,
//!   lossy string), `extensionsPath` (effective user extension root resolved by
//!   `UserExtensionDirectory`: CLI `--extensions-dir` > `Lodge` >
//!   `<FiddeeRoot>/extensions`, lossy string) and `devLog` (`Trace` env value, owned by
//!   `Common::Probe::Diagnostics::Trace::Variable_Trace::Const`, or `null`);
//!   creates `<logsPath>/window1` before returning.
//! - `MUST` propagate `app_data_dir` and `home_dir` resolver failures as `Err`
//!   rather than returning empty paths (mechanism: `Result` via
//!   `map_err(...)?`).
//! - `MUST` derive `logsPath` from `DevLog::SessionTimestamp` so
//!   `Mountain.dev.log` and VS Code's log directory share one session path.
//! - Refuses an unresolved or user-only extension scan path when ... returns
//!   `""` for `builtinExtensionsPath` (mechanism: `Default` on
//!   `Option<String>`).
//! - Refuses a `create_dir_all` failure when ... ignored, paths still returned
//!   (mechanism: `let _`).
//!
//! ## Limits
//!
//! - Does not verify that `<logsPath>/window1` was created.
//! - `builtinExtensionsPath` is not created or validated beyond `is_dir`.
//! - `devLog` reads the `Trace` environment variable at call time.
//! - Always `Ok` except the two path-resolver failures.

/// Returns the resolved boot paths and creates the session log directory.
///
/// # Errors
///
/// Returns `Err` when `app_data_dir` or `home_dir` cannot be resolved.
pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:std::sync::Arc<crate::RunTime::ApplicationRunTime::Struct>,
) -> Result<Value, String> {
	let PathResolver = ApplicationHandle.path();

	// The built-in extensions root is whatever the scan-path configuration
	// resolved for this run, never a layout guessed from the page origin.
	let ScanPaths:Vec<std::path::PathBuf> = RunTime
		.Environment
		.ApplicationState
		.Extension
		.Registry
		.GetExtensionScanPaths();

	let BuiltinExtensions = M!(ScanPaths
		.iter()
		.find(|Each| {
			Each.is_dir()

				&& !crate::ExtensionManagement::Scanner::Scan::Directory::IsUserExtensionScanPath::Fn(
					Each,
				)
		})
		.map(|Each| M!(Each |> Lossy))
		|> Default);

	// Propagate path resolver failures rather than returning empty PathBuf:
	// an empty AppDataDir produces paths like URI.joinPath("", "extensions")
	// that crash VS Code's boot.
	let AppDataDir = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
		&ApplicationHandle,
	)
	.map_err(|E| {
		format!("nativeHost:getEnvironmentPaths app_data_dir failed: {}", E)
	})?;

	let HomeDir = PathResolver.home_dir().map_err(|E| {
		format!("nativeHost:getEnvironmentPaths home_dir failed: {}", E)
	})?;

	let TmpDir = std::env::temp_dir();

	// The renderer's extension scanner must read the same user extension root
	// Mountain scans. `UserExtensionDirectory` owns the CLI/Lodge/default
	// precedence and leading `~/` expansion, so reuse it instead of duplicating
	// the resolution here.
	let UserExtensionsDirectory =
		crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::UserExtensionDirectory::Fn();

	// Logs go under {appDataDir}/logs/{sessionTimestamp}/ - same tree as all
	// other VS Code data, not Tauri's separate app_log_dir(). VS Code requires
	// a session-timestamped subdir for log rotation. `DevLog::SessionTimestamp`
	// is the single source of truth so that `Mountain.dev.log` (written by
	// DevLog) and VS Code's `window1/output/*.log` files (written into
	// `logsPath`) share one directory per session.
	let SessionLogRoot = AppDataDir
		.join("logs")
		.join(crate::IPC::DevLog::SessionTimestamp::Fn());

	let SessionLogWindowDir = SessionLogRoot.join("window1");

	if let Err(Error) = std::fs::create_dir_all(&SessionLogWindowDir) {
		dev_log!(
			"config",
			"warn: getEnvironmentPaths: cannot create log directory {}: {Error}",
			SessionLogWindowDir.display()
		);
	}

	dev_log!(
		"config",
		"getEnvironmentPaths: userDataDir={} logsPath={} homeDir={}",
		AppDataDir.display(),
		SessionLogRoot.display(),
		HomeDir.display()
	);

	let DevLogEnvironmentValue =
		M!(std::env::var(Diagnostics::Trace::Variable_Trace::Const) |> Default);

	Ok(json!({
		"builtinExtensionsPath": BuiltinExtensions,
		"devLog": if DevLogEnvironmentValue.is_empty() { Value::Null } else { json!(DevLogEnvironmentValue) },
		"extensionsPath": UserExtensionsDirectory.to_string_lossy(),
		"homeDir": HomeDir.to_string_lossy(),
		"logsPath": SessionLogRoot.to_string_lossy(),
		"tmpDir": TmpDir.to_string_lossy(),
		"userDataDir": AppDataDir.to_string_lossy(),
	}))
}

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};
use Common::Probe::Diagnostics;
