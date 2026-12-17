//! # Mountain::IPC::WindServiceHandlers::Workspaces::DeleteUntitledWorkSpace
//!
//! ## What this is
//!
//! Wire method `workspaces:deleteUntitledWorkspace`: removes an untitled
//! `.code-workspace` file after canonicalising it and confirming it lives
//! inside the app-data `.untitled-workspaces` directory.
//!
//! ## What it refuses
//!
//! - A missing `configPath` or a path outside the untitled directory: silent
//!   `null`; app-data or remove failures: formatted error strings.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Argument = M!(Arguments |> First |> Clone |> Default);

	let ConfigPath = M!(Text_Value(Argument, "configPath")).to_string();

	if ConfigPath.is_empty() {
		dev_log!("workspaces", "deleteUntitledWorkspace: no configPath");

		return Ok(Value::Null);
	}

	let PathResolver = ApplicationHandle.path();

	let AppDataDir = PathResolver.app_data_dir().map_err(|E| {
		format!("workspaces:deleteUntitledWorkspace app_data_dir: {}", E)
	})?;

	let UntitledDir = AppDataDir.join(".untitled-workspaces");

	let Target = std::path::PathBuf::from(&ConfigPath);

	let IsInUntitledDir = Target
		.canonicalize()
		.ok()
		.zip(UntitledDir.canonicalize().ok())
		.map(|(T, U)| T.starts_with(U))
		.unwrap_or(false);

	if !IsInUntitledDir {
		dev_log!(
			"workspaces",
			"deleteUntitledWorkspace: rejected path outside untitled dir: {}",
			ConfigPath
		);

		return Ok(Value::Null);
	}

	tokio::fs::remove_file(&Target).await.map_err(|E| {
		format!("workspaces:deleteUntitledWorkspace remove: {}", E)
	})?;

	dev_log!("workspaces", "deleteUntitledWorkspace: removed {}", ConfigPath);

	Ok(Value::Null)
}
