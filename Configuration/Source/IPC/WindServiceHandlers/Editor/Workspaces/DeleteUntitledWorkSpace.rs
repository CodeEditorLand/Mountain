//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Workspaces::DeleteUntitledWorkSpace: untitled workspace deletion
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle, Arguments: Vec<Value>) -> Result<Value,
//!   String>`: canonicalises the first argument's `configPath` and removes it
//!   only when it lies inside app-data `.untitled-workspaces`; returns `null`.
//! - Refuses a missing or empty `configPath`, or a path whose canonical form is
//!   outside the untitled directory, with `Ok(Value::Null)` after logging
//!   (mechanism: empty check / `match`).
//! - Refuses app-data or removal failures with `Err(String)` naming the step
//!   (mechanism: `Result`/`map_err`).
//!
//! ## Limits
//!
//! - A path that fails to canonicalise (missing file, unreadable parent) is
//!   treated like an outside path and returns `null`.
//! - Does not verify the target is a regular file before removal.

/// Removes an untitled `.code-workspace` file when it lies inside the
/// app-data `.untitled-workspaces` directory; returns `null` otherwise.
///
/// # Errors
///
/// Returns a formatted error string when the app-data directory cannot be
/// resolved or the file cannot be removed.
pub async fn Fn(
	ApplicationHandle: AppHandle,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Argument = M!(Arguments |> First |> Clone |> Default);

	let ConfigPath = M!(Text_Value(Argument, "configPath")).to_string();

	if ConfigPath.is_empty() {
		dev_log!("workspaces", "deleteUntitledWorkspace: no configPath");

		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Workspaces:DeleteUntitledWorkSpace",
			),
		);
	}

	let AppDataDir = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::UserdataDir::Resolve::Fn(
		&ApplicationHandle,
	)
	.map_err(|E| {
		format!("workspaces:deleteUntitledWorkspace app_data_dir: {}", E)
	})?;

	let UntitledDir = AppDataDir.join(".untitled-workspaces");

	let Target = std::path::PathBuf::from(&ConfigPath);

	if !Hosted::File::Reads::Canonical::Resolve(&Target)
		.ok()
		.zip(Hosted::File::Reads::Canonical::Resolve(&UntitledDir).ok())
		.map(|(T, U)| T.starts_with(U))
		.unwrap_or(false)
	{
		dev_log!(
			"workspaces",
			"deleteUntitledWorkspace: rejected path outside untitled dir: {}",
			ConfigPath
		);

		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Workspaces:DeleteUntitledWorkSpace",
			),
		);
	}

	tokio::fs::remove_file(&Target).await.map_err(|E| {
		format!("workspaces:deleteUntitledWorkspace remove: {}", E)
	})?;

	dev_log!("workspaces", "deleteUntitledWorkspace: removed {}", ConfigPath);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Workspaces:DeleteUntitledWorkSpace",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
