//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetName: return the first folder name
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `workspaces:getName`; returns the display name of the first workspace
//!   folder, or `null` when there are no folders.
//! - `MUST` use the stored name when non-empty, otherwise the last URI path
//!   segment, otherwise `"Untitled"` (mechanism:
//!   `WorkSpaceFolderStateDTO::GetDisplayName`).
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Reads only the first folder; later folders and their names are ignored.

/// Returns the first workspace folder's display name, or `null`.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Name = RunTime
		.Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.into_iter()
		.next()
		.map(|F| F.GetDisplayName());

	Ok(Name.map(|N| json!(N)).unwrap_or(Value::Null))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
