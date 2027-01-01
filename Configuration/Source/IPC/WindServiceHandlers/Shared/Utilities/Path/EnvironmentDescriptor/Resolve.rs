//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::EnvironmentDescriptor::Resolve: resolve the host environment descriptor
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle, ScanPaths: &[PathBuf]) ->
//!   Result<Schema::EnvironmentDescriptorSchema, String>`: resolves the one
//!   host environment descriptor: `userDataDir` (`UserdataDir::Resolve`: cached
//!   base > CLI `--user-data-dir` > `USER_DATA_PATH` > Tauri `app_data_dir`),
//!   `logsPath` (`<userDataDir>/logs/<DevLog::SessionTimestamp>`), `homeDir`
//!   (Tauri `home_dir`), `tmpDir` (`std::env::temp_dir`),
//!   `builtinExtensionsPath` (first existing non-user extension scan path,
//!   lossy string, else `""`), `extensionsPath` (`UserExtensionDirectory`: CLI
//!   `--extensions-dir` > `Lodge` > `<FiddeeRoot>/extensions`, lossy string)
//!   and `devLog` (`Trace` environment value, `null` when unset or empty);
//!   creates `<logsPath>/window1` best-effort.
//! - `MUST` propagate `app_data_dir` and `home_dir` resolver failures as `Err`
//!   rather than returning empty paths (mechanism: `map_err(...)?`).
//! - `MUST` derive `logsPath` from `DevLog::SessionTimestamp` so
//!   `Mountain.dev.log` and VS Code's log directory share one session path.
//! - Refuses an unresolved or user-only extension scan path by returning `""`
//!   for `builtinExtensionsPath`.
//! - Refuses a `create_dir_all` failure when creating the log window directory
//!   by logging a warning and still returning the paths.
//!
//! ## Limits
//!
//! - Does not verify that `<logsPath>/window1` was created.
//! - `builtinExtensionsPath` is not created or validated beyond `is_dir`.
//! - `devLog` reads the `Trace` environment variable at call time.
//! - Always `Ok` except the two path-resolver failures.

/// Resolves the one host environment descriptor and creates the session log
/// window directory best-effort.
///
/// # Errors
///
/// Returns `Err` when `userDataDir` (`app_data_dir`) or `homeDir` cannot be
/// resolved.
pub fn Fn(
	ApplicationHandle: &tauri::AppHandle,

	ScanPaths: &[std::path::PathBuf],
) -> Result<Schema::EnvironmentDescriptorSchema, String> {
	let PathResolver = ApplicationHandle.path();

	// The built-in extensions root is whatever the scan-path configuration
	// resolved for this run, never a layout guessed from the page origin.
	let BuiltinExtensions = ScanPaths
		.iter()
		.find(|Each| {
			Each.is_dir()

				&& !crate::ExtensionManagement::Scanner::Scan::Directory::IsUserExtensionScanPath::Fn(
					Each,
				)
		})
		.map(|Each| Each.to_string_lossy().into_owned())
		.unwrap_or_default();

	// Propagate path resolver failures rather than returning empty PathBuf:
	// an empty AppDataDir produces paths like URI.joinPath("", "extensions")
	// that crash VS Code's boot.
	let AppDataDir = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
		&ApplicationHandle,
	)
	.map_err(|Error| format!("environmentDescriptor: app_data_dir failed: {Error}"))?;

	let HomeDir = PathResolver.home_dir().map_err(|Error| {
		format!("environmentDescriptor: home_dir failed: {Error}")
	})?;

	let TmpDir = std::env::temp_dir();

	// The renderer's extension scanner must read the same user extension root
	// Mountain scans. `UserExtensionDirectory` owns the CLI/Lodge/default
	// precedence and leading `~/` expansion, so reuse it instead of duplicating
	// the resolution here.
	let UserExtensionsDirectory =
		crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::UserExtensionDirectory::Fn();

	// Logs go under {userDataDir}/logs/{sessionTimestamp}/ - same tree as all
	// other VS Code data, not Tauri's separate app_log_dir(). VS Code requires
	// a session-timestamped subdir for log rotation. `DevLog::SessionTimestamp`
	// is the single source of truth so that `Mountain.dev.log` (written by
	// DevLog) and VS Code's `window1/output/*.log` files (written into
	// `logsPath`) share one directory per session.
	let SessionLogRoot = AppDataDir
		.join(Common::Profile::Layout::Runtime::LogsDirectory::Const)
		.join(crate::IPC::DevLog::SessionTimestamp::Fn());

	let SessionLogWindowDir = SessionLogRoot.join("window1");

	if let Err(Error) = std::fs::create_dir_all(&SessionLogWindowDir) {
		dev_log!(
			"config",
			"warn: getEnvironmentPaths: cannot create log directory {}: {Error}",
			SessionLogWindowDir.display()
		);
	}

	let DevLogEnvironmentValue = Hosted::Environment::Read::String(
		Diagnostics::Trace::Variable_Trace::Const,
	)
	.unwrap_or_default();

	let DevLog = if DevLogEnvironmentValue.is_empty() {
		None
	} else {
		Some(DevLogEnvironmentValue)
	};

	Ok(Schema::EnvironmentDescriptorSchema {
		schema: Schema::Const.to_string(),

		user_data_dir: AppDataDir.to_string_lossy().into_owned(),

		logs_path: SessionLogRoot.to_string_lossy().into_owned(),

		home_dir: HomeDir.to_string_lossy().into_owned(),

		tmp_dir: TmpDir.to_string_lossy().into_owned(),

		builtin_extensions_path: BuiltinExtensions,

		extensions_path: UserExtensionsDirectory.to_string_lossy().into_owned(),

		dev_log: DevLog,
	})
}

use tauri::Manager;
use Common::{EnvironmentDescriptor::Schema, Probe::Diagnostics};
