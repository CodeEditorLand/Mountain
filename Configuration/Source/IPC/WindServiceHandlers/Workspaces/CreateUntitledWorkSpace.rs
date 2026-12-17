//! # Mountain::IPC::WindServiceHandlers::Workspaces::CreateUntitledWorkSpace
//!
//! ## What this is
//!
//! Wire method `workspaces:createUntitledWorkspace`: writes an empty
//! `.code-workspace` into the app-data `.untitled-workspaces` directory and
//! returns VS Code's `{ configPath, id }` workspace identifier shape.
//!
//! ## What it refuses
//!
//! - App-data, mkdir or write failures: formatted error strings.

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	let PathResolver = ApplicationHandle.path();

	let AppDataDir = PathResolver.app_data_dir().map_err(|E| {
		format!("workspaces:createUntitledWorkspace app_data_dir: {}", E)
	})?;

	let UntitledDir = AppDataDir.join(".untitled-workspaces");

	tokio::fs::create_dir_all(&UntitledDir).await.map_err(|E| {
		format!("workspaces:createUntitledWorkspace mkdir: {}", E)
	})?;

	let ID = uuid::Uuid::new_v4();

	let FileName = format!("Untitled-{}.code-workspace", ID);

	let FilePath = UntitledDir.join(&FileName);

	tokio::fs::write(&FilePath, r#"{"folders":[],"settings":{}}"#)
		.await
		.map_err(|E| {
			format!("workspaces:createUntitledWorkspace write: {}", E)
		})?;

	let FilePathStr = FilePath.to_string_lossy().to_string();

	dev_log!(
		"workspaces",
		"createUntitledWorkspace: id={} path={}",
		ID,
		FilePathStr
	);

	Ok(json!({ "configPath": FilePathStr, "id": ID.to_string() }))
}
