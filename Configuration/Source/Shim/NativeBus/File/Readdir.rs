//! # LibraryMountain::Shim::NativeBus::File::Readdir: list a directory
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Value, String>`: lists the directory at arg 0 with
//!   `name`, `isDirectory` and `isSymlink` per entry.
//!
//! ## Limits
//!
//! - Returns `Err` when the path is missing or invalid, or the directory cannot
//!   be read.

/// Lists the directory at arg 0 with `name`, `isDirectory` and `isSymlink`
/// per entry.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or the directory cannot
/// be read.
pub(in super::super) async fn Fn(args:&[Value]) -> Result<Value, String> {

	let path = extract_path(args.first().ok_or("file:readdir missing path")?)?;

	dev_log!("nativebus", "file:readdir {}", path);

	let mut entries = tokio::fs::read_dir(&path)
		.await
		.map_err(|e| format!("file:readdir failed for {}: {}", path, e))?;

	let mut result:Vec<(String, u64)> = Vec::new();

	while let Ok(Some(entry)) = entries.next_entry().await {
		let file_name = entry.file_name();

		let name = M!(file_name |> Lossy);

		// Use synchronous metadata to get file type (faster, avoids
		// another async call per entry; the OS already has the inode
		// cached from readdir).
		let file_type = entry.path().metadata().ok().map(|m| m.file_type());

		let is_dir = file_type.as_ref().map(|t| t.is_dir()).unwrap_or(false);

		#[cfg(unix)]
		let is_symlink =
			file_type.as_ref().map(|t| t.is_symlink()).unwrap_or(false);

		#[cfg(not(unix))]
		let is_symlink = false;

		result.push((
			name,

			(if is_symlink {
				64
			} else if is_dir {
				2
			} else {
				1
			}),
		));
	}

	// `read_dir` yields filesystem order; sort by name so the reply is
	// deterministic across filesystems.
	result.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(json!(
		result
			.into_iter()
			.map(|(Name, FileType)| json!([Name, FileType]))
			.collect::<Vec<_>>()
	))
}

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path,
	dev_log,
};
