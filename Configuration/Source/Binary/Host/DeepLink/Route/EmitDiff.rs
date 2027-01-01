//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitDiff: emit a diff target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Paths>) -> Result<(), String>`: emits
//!   `sky://command/execute` for `_workbench.diff` with the left and right file
//!   URI components, mirroring VS Code's two-file `--diff`.
//! - Refuses a path list that is not exactly two files (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Fire-and-forget; only proves the event was emitted.

/// Emits `_workbench.diff` for two files.
pub(super) fn Fn(
	AppHandle: &AppHandle,

	Paths: &[PathBuf],
) -> Result<(), String> {
	let (Some(Left), Some(Right)) = (Paths.first(), Paths.get(1)) else {
		return Err(String::from("--Diff expects exactly two paths"));
	};

	let LeftURI =
		crate::VSCode::base::common::uri::URI::file::Fn(Left.to_string_lossy());

	let RightURI = crate::VSCode::base::common::uri::URI::file::Fn(
		Right.to_string_lossy(),
	);

	EmitCommand::Fn(AppHandle, "_workbench.diff", json!([LeftURI, RightURI]))
}

use std::path::PathBuf;

use serde_json::json;
use tauri::AppHandle;

use super::EmitCommand;
