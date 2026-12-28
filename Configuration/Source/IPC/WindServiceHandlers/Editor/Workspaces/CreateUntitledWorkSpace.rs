//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspaces::CreateUntitledWorkSpace: untitled workspace creation
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle) -> Result<Value, String>`: creates the
//!   app-data `.untitled-workspaces` directory, writes an empty
//!   `Untitled-<UUID>.code-workspace` file (`{"folders":[],"settings":{}}`) and
//!   returns `{"configPath": <Path>, "id": <UUID>}`.
//! - `MUST` use a fresh v4 UUID for the file name and returned id.
//! - Refuses app-data, directory-creation or write failures with `Err(String)`
//!   naming the step (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - Does not clean up the directory or file if a later step fails.
//! - Does not guarantee the file is visible to another process immediately.

/// Creates a new empty untitled `.code-workspace` file and returns its
/// `configPath` and `id`.
///
/// # Errors
///
/// Returns a formatted error string when the app-data directory cannot be
/// resolved, the `.untitled-workspaces` directory cannot be created, or the
/// workspace file cannot be written.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	let AppDataDir = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
		&ApplicationHandle,
	)
	.map_err(|E| {
		format!("workspaces:createUntitledWorkspace app_data_dir: {}", E)
	})?;

	let UntitledDir = AppDataDir.join(".untitled-workspaces");

	tokio::fs::create_dir_all(&UntitledDir).await.map_err(|E| {
		format!("workspaces:createUntitledWorkspace mkdir: {}", E)
	})?;

	let ID = Hosted::Identity::UUID::Mint();

	let FileName = format!("Untitled-{}.code-workspace", ID);

	let FilePath = UntitledDir.join(&FileName);

	M!((tokio::fs::write(
		&FilePath,

		include_str!("CreateUntitledWorkSpace/Empty.code-workspace"),
	)
	.await) |> Context("workspaces:createUntitledWorkspace write"))?;

	let FilePathStr = M!(FilePath |> Lossy);

	dev_log!(
		"workspaces",

		"createUntitledWorkspace: id={} path={}",

		ID,

		FilePathStr
	);

	Ok(json!({ "configPath": FilePathStr, "id": ID.to_string() }))
}

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

use crate::dev_log;
