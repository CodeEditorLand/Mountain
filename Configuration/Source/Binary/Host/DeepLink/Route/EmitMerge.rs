//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitMerge: emit a merge target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <Paths>) -> Result<(), String>`: emits
//!   `sky://command/execute` for `_open.mergeEditor` with one argument object
//!   `{ base, input1, input2, output }` carrying the four file URI components,
//!   mirroring VS Code's `--merge path1 path2 base result`.
//! - Refuses a path list that is not exactly four files (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Fire-and-forget; only proves the event was emitted.

/// Emits `_open.mergeEditor` for the four merge paths.
pub(super) fn Fn(AppHandle:&AppHandle, Paths:&[PathBuf]) -> Result<(), String> {

	let (Some(Path1), Some(Path2), Some(Base), Some(ResultPath)) = (
		Paths.first(),

		Paths.get(1),

		Paths.get(2),

		Paths.get(3),
	) else {
		return Err(String::from(
			"--Merge expects PATH1, PATH2, BASE and RESULT",
		));
	};

	let URI = |Path:&PathBuf| {
		crate::VSCode::base::common::uri::URI::file::Fn(Path.to_string_lossy())
	};

	EmitCommand::Fn(
		AppHandle,

		"_open.mergeEditor",

		json!([{
			"base": URI(Base),

			"input1": URI(Path1),

			"input2": URI(Path2),

			"output": URI(ResultPath),
		}]),
	)
}

use std::path::PathBuf;

use serde_json::json;

use tauri::AppHandle;

use super::EmitCommand;
