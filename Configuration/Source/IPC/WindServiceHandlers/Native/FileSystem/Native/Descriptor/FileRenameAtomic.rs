//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileRenameAtomic: renames a path, optionally removing an existing target first
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: renames `Arguments[0]`
//!   to `Arguments[1]`; `Arguments[2].overwrite` (default `true`) decides
//!   whether an existing target is removed first.
//! - `MUST NOT` silently replace an existing target when `overwrite` is
//!   `false`: returns `"Failed to rename: <source> -> <target> (target exists
//!   and overwrite is false)"` (mechanism: `if !Overwrite`/`Result`).
//! - `MUST` delegate the rename to `FileRenameNative` so the
//!   `$onWillRunFileOperation` participants and `$acceptDidRenameFiles` fire
//!   the same way (mechanism: direct call).
//! - Refuses missing source/target and remove/rename failures as `Err(String)`
//!   (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Not crash-atomic: an existing target is removed before the rename runs.
//! - The will participants run inside `FileRenameNative` after an existing
//!   target was removed, so a participant edit cannot rely on the old target.
//! - `overwrite` defaults to `true` when absent or not a bool.
//!
//! Because: the workbench's disk file-system provider client calls
//! `file:renameFileAtomic` for editor saves that replace a file, and an
//! absent handler would fall through as an unknown command.

/// Renames a path, optionally removing an existing target first.
///
/// # Errors
///
/// Returns `Err(String)` when the source or target is missing, an existing
/// target cannot be removed, `overwrite` is `false` with a target present, or
/// the delegated rename fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Source =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing source path")?)?;

	let Target =
		extract_path_from_arg(Arguments.get(1).ok_or("Missing target path")?)?;

	let Overwrite = Arguments
		.get(2)
		.and_then(|Each| Each.get("overwrite"))
		.and_then(Value::as_bool)
		.unwrap_or(true);

	if std::path::Path::new(&Target).exists() {
		if !Overwrite {
			return Err(format!(
				"Failed to rename: {} -> {} (target exists and overwrite is \
				 false)",
				Source, Target
			));
		}

		match std::path::Path::new(&Target).is_dir() {
			true => {
				tokio::fs::remove_dir_all(&Target).await.map_err(|Error| {
					format!("Failed to replace directory {}: {Error}", Target)
				})?;
			},

			false => {
				tokio::fs::remove_file(&Target).await.map_err(|Error| {
					format!("Failed to replace file {}: {Error}", Target)
				})?;
			},
		}

		dev_log!(
			"vfs",
			"file:renameFileAtomic removed existing target {}",
			Target
		);
	}

	FileRenameNative::Fn(RunTime, Arguments).await
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		Native::FileSystem::Native::File::FileRenameNative,
		Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
