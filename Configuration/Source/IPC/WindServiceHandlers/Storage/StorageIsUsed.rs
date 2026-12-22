//! # LibraryMountain::IPC::WindServiceHandlers::Storage::StorageIsUsed: storage:isUsed
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `storage:isUsed`; answers `true` when the path in argument 0's `payload`
//!   field (or argument 0 itself when it is a string) is the directory holding
//!   the active global or workspace memento file, or lies inside it, and
//!   `false` otherwise.
//! - `MUST` compare normalized paths (lowercased and `/`-separated on Windows)
//!   so VS Code's URI identity rules match the filesystem comparison.
//! - `MUST` answer `false` for a missing or empty path, and never return `Err`
//!   (mechanism: `unwrap_or` and constant `Ok`).
//!
//! ## Limits
//!
//! - Only the directories of the two active memento files count as storage;
//!   other files under the user-data tree are not inspected.
//! - Does not open the storage file or check that it is non-empty; the
//!   configured storage directory path is the criterion, matching VS Code's
//!   `storageMainService.isUsed` path-identity check.

use std::{path::Path, sync::Arc};

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Normalize a path for comparison: Windows paths are lowercased and use `/`.
#[cfg(windows)]
fn Normalize(Path:&Path) -> String {

	Path.to_string_lossy().replace('\\', "/").to_lowercase()
}

/// Normalize a path for comparison: Unix paths are case-sensitive.
#[cfg(not(windows))]
fn Normalize(Path:&Path) -> String { Path.to_string_lossy().into_owned() }

/// Whether `Requested` is `Directory` or lies below it.
fn Contains(Requested:&str, Directory:&str) -> bool {

	let Trimmed = Directory.trim_end_matches('/');

	!Trimmed.is_empty()

		&& (Requested == Trimmed
			|| Requested.starts_with(&format!("{Trimmed}/")))
}

/// Answers whether the requested path is inside an active storage directory.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let Requested = Arguments
		.first()
		.and_then(|Argument| Argument.get("payload"))
		.and_then(Value::as_str)
		.or_else(|| Arguments.first().and_then(Value::as_str))
		.unwrap_or("");

	if Requested.is_empty() {
		return Ok(json!(false));
	}

	let Requested = Normalize(Path::new(Requested));

	let GlobalDirectory = {
		RunTime
			.Environment
			.ApplicationState
			.GlobalMementoPath
			.lock()
			.parent()
			.map(|Parent| Parent.to_path_buf())
	};

	let WorkspaceDirectory = {
		RunTime
			.Environment
			.ApplicationState
			.WorkSpaceMementoPath
			.lock()
			.as_ref()
			.and_then(|Stored| {
				Stored.parent().map(|Parent| Parent.to_path_buf())
			})
	};

	let InUse = [GlobalDirectory, WorkspaceDirectory]
		.into_iter()
		.flatten()
		.any(|Directory| Contains(&Requested, &Normalize(&Directory)));

	Ok(json!(InUse))
}

#[cfg(test)]
mod Test {
	use super::*;

	/// A path equal to or below a storage directory is in use; a sibling is not.
	#[test]
	fn contains_checks_directory_boundary() {
		assert!(Contains(
			"c:/app/User/globalStorage/global.json",

			"c:/app/User/globalStorage"
		));

		assert!(Contains(
			"c:/app/User/globalStorage",

			"c:/app/User/globalStorage/"
		));

		assert!(!Contains(
			"c:/app/User/globalStorage-old/global.json",

			"c:/app/User/globalStorage"
		));

		assert!(!Contains("c:/app/User/global.json", ""));
	}
}
