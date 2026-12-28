//! # LibraryMountain::Shim::NativeBus::File::Stat: file metadata
//!
//! ## Contract
//!
//! - `Fn(args) -> Result<Value, String>`: returns metadata for the path at arg
//!   0: timestamps, size, type flags, `readonly`, and Unix `permissions`.
//!
//! ## Limits
//!
//! - Returns `Err` when the path is missing or invalid, or metadata fails.

/// Returns metadata for the path at arg 0: timestamps, size, type flags,
/// `readonly`, and Unix `permissions`.
///
/// # Errors
///
/// Returns `Err` when the path is missing or invalid, or metadata fails.
pub(in super::super) async fn Fn(args:&[Value]) -> Result<Value, String> {

	let path = extract_path(args.first().ok_or("file:stat missing path")?)?;

	dev_log!("nativebus", "file:stat {}", path);

	let metadata = tokio::fs::metadata(&path).await.map_err(|e| {
		if e.kind() == std::io::ErrorKind::NotFound {
			format!("file:stat: {} resource not found (path: {})", e, path)
		} else {
			format!("file:stat failed for {}: {}", path, e)
		}
	})?;

	let is_file = metadata.is_file();

	let is_dir = metadata.is_dir();

	#[cfg(unix)]
	let is_symlink = metadata.is_symlink();

	#[cfg(not(unix))]
	let is_symlink = false;

	let size = metadata.len();

	let modified = metadata
		.modified()
		.map(|t| {
			t.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_millis() as u64)
				.unwrap_or(0)
		})
		.unwrap_or(0);

	let created = metadata
		.created()
		.map(|t| {
			t.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_millis() as u64)
				.unwrap_or(0)
		})
		.unwrap_or(0);

	#[cfg(unix)]
	let (readonly, permissions) = {
		let mode = metadata.permissions().mode();

		use std::os::unix::fs::PermissionsExt;

		(mode & 0o222 == 0, Some(mode & 0o777))
	};

	#[cfg(not(unix))]
	let (readonly, permissions) =
		(metadata.permissions().readonly(), None::<u32>);

	let mut result = json!({
		// Canonical VS Code `IStat` shape (same as the native `file:stat`
		// handler): Wind's provider reads `type` (1 file, 2 directory,
		// 64 symlink).
		"ctime": created,
		"isDirectory": is_dir,
		"isFile": is_file,
		"isSymlink": is_symlink,
		"mtime": modified,
		"readonly": readonly,
		"size": size,
		"type": if is_symlink { 64 } else if is_dir { 2 } else { 1 },
	});

	match permissions {
		Some(perm) => {
			result["permissions"] = json!(perm);
		},

		None => {},
	}

	Ok(result)
}

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path,
	dev_log,
};
