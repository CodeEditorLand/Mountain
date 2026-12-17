//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileReaddirNative
//!
//! ## What this is
//!
//! Wire method `file:readdir` returning `[[name, fileType]]` matching VS Code's
//! `ReadDirResult` (`FileType`: File=1, Directory=2, SymbolicLink=64); logged
//! at the default-visible `vfs` level because it is the primary Explorer probe.
//!
//! ## What it refuses
//!
//! - Missing path or read failures: formatted error strings (not-found
//!   distinguished from other errors).

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Path = extract_path_from_arg(
		Arguments.get(0).ok_or("Missing directory path")?,
	)?;

	// Emit at the default-visible `vfs` level instead of
	// `vfs-verbose`: readdir fires at most once per folder expand
	// (unlike stat which fires per probe), and it is the primary
	// observable for "is the Explorer view calling through to
	// Mountain?" diagnostics. The handler itself stays cheap.
	dev_log!("vfs", "readdir: {}", Path);

	let mut Entries = tokio::fs::read_dir(&Path).await.map_err(|E| {
		if E.kind() == std::io::ErrorKind::NotFound {
			format!("readdir: {} resource not found ({})", Path, E)
		} else {
			format!("Failed to readdir: {} ({})", Path, E)
		}
	})?;

	let mut Result = Vec::new();

	while let Some(Entry) =
		Entries.next_entry().await.map_err(|E| E.to_string())?
	{
		let Name = Entry.file_name().to_string_lossy().to_string();

		let FileType = Entry.file_type().await.map_err(|E| E.to_string())?;

		let TypeValue = if FileType.is_symlink() {
			64
		} else if FileType.is_dir() {
			2
		} else {
			1
		};

		Result.push(json!([Name, TypeValue]));
	}

	Ok(json!(Result))
}
