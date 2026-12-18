//! # Mountain::IPC::WindServiceHandlers::NativeHost::GetEnvironmentPaths
//!
//! ## What this is
//!
//! Wire method `nativeHost:getEnvironmentPaths`: returns `userDataDir`,
//! `logsPath` (session-timestamped via `DevLog::SessionTimestamp`),
//! `homeDir`, `tmpDir` and `devLog` (`Trace` env or `null`); creates
//! `logs/<session>/window1` on first call.
//!
//! ## What it refuses
//!
//! - App-data or home resolver failures: propagated rather than returning empty
//!   paths (which crash VS Code's boot).

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:std::sync::Arc<
		crate::RunTime::ApplicationRunTime::ApplicationRunTime,
	>,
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

	let BuiltinExtensions = ScanPaths
		.iter()
		.find(|Each| {
			Each.is_dir()
				&& !crate::ExtensionManagement::Scanner::IsUserExtensionScanPath(
					Each,
				)
		})
		.map(|Each| Each.to_string_lossy().to_string())
		.unwrap_or_default();

	// Propagate path resolver failures rather than returning empty PathBuf.
	// An empty AppDataDir produces paths like URI.joinPath("", "extensions")
	// which crash VS Code's boot - same class as the dataFolderName bug.
	let AppDataDir = PathResolver.app_data_dir().map_err(|E| {
		format!("nativeHost:getEnvironmentPaths app_data_dir failed: {}", E)
	})?;

	let HomeDir = PathResolver.home_dir().map_err(|E| {
		format!("nativeHost:getEnvironmentPaths home_dir failed: {}", E)
	})?;

	let TmpDir = std::env::temp_dir();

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

	let _ = std::fs::create_dir_all(&SessionLogWindowDir);

	dev_log!(
		"config",
		"getEnvironmentPaths: userDataDir={} logsPath={} homeDir={}",
		AppDataDir.display(),
		SessionLogRoot.display(),
		HomeDir.display()
	);

	let DevLogEnvironmentValue = M!(std::env::var("Trace") |> Default);

	Ok(json!({
		"userDataDir": AppDataDir.to_string_lossy(),
		"logsPath": SessionLogRoot.to_string_lossy(),
		"homeDir": HomeDir.to_string_lossy(),
		"tmpDir": TmpDir.to_string_lossy(),
		"builtinExtensionsPath": BuiltinExtensions,
		"devLog": if DevLogEnvironmentValue.is_empty() { Value::Null } else { json!(DevLogEnvironmentValue) },
	}))
}
