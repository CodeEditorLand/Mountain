//! Wire method: `nativeHost:getEnvironmentPaths`.
//! Returns paths used by VS Code's `ResolveConfiguration` to locate user-data,
//! logs, home, and temp directories. The session-timestamped logs subdirectory
//! is created on first call so VS Code can write output files immediately.

use FactoryMacro::T;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	let PathResolver = ApplicationHandle.path();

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

	let DevLogEnvironmentValue = T!(std::env::var("Trace") |> Default);

	Ok(json!({
		"userDataDir": AppDataDir.to_string_lossy(),
		"logsPath": SessionLogRoot.to_string_lossy(),
		"homeDir": HomeDir.to_string_lossy(),
		"tmpDir": TmpDir.to_string_lossy(),
		"devLog": if DevLogEnvironmentValue.is_empty() { Value::Null } else { json!(DevLogEnvironmentValue) },
	}))
}
