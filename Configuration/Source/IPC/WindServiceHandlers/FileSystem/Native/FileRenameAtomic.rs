//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileRenameAtomic
//!
//! ## What this is
//!
//! Wire method `file:renameFileAtomic`: the workbench's atomic overwrite
//! rename - `[resource, target, opts]` where `opts.overwrite` (default true)
//! decides whether an existing target is replaced. Removes an existing target
//! (file or empty/non-empty directory) when overwriting, then delegates to
//! `FileRenameNative` (the `file:rename` handler) so the Cocoon
//! `$acceptDidRenameFiles` notification fires the same way.
//!
//! ## Why it exists
//!
//! The workbench's disk file-system provider client calls
//! `file:renameFileAtomic` for editor saves that replace a file; without a
//! handler the save-rename path fell through as an unknown command.
//!
//! ## What it refuses
//!
//! - Missing source/target: the `FileRenameNative` error strings.
//! - A target that exists and `overwrite` is false: an error naming the target,
//!   never a silent replace.

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		FileSystem::Native::FileRenameNative,
		Utilities::PathExtraction::Fn as extract_path_from_arg,
	},
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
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

	FileRenameNative::Fn(Arguments).await
}
