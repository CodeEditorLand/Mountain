//! # LibraryMountain::IPC::WindServiceHandlers::FileSystem::Native::FileDeleteNative
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: deletes `Arguments[0]` (file,
//!   empty directory, or directory tree when `Arguments[1].recursive` is
//!   `true`), spawns `$acceptDidDeleteFiles` and returns `null`.
//! - `Recursive` defaults to `false` when absent or not a bool (mechanism:
//!   `Flagged` + `Default`).
//! - Refuses a missing path (`"Missing file path"`) and delete failures
//!   (`"Failed to delete: <path> (<error>)"`) as `Err(String)` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - `useTrash` is ignored: deletion is permanent.
//! - Notification runs in a spawned task; its failure is logged, not returned.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

/// Deletes a file or directory and notifies Cocoon that it was removed.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or the delete
/// fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Path =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing file path")?)?;

	let Recursive = M!(
		Arguments
			|> Key(1)
			|> Objected
			|> Child("recursive")
			|> Flagged
			|> Default
	);

	if std::path::Path::new(&Path).is_dir() {
		if Recursive {
			tokio::fs::remove_dir_all(&Path).await
		} else {
			tokio::fs::remove_dir(&Path).await
		}
	} else {
		tokio::fs::remove_file(&Path).await
	}
	.map_err(|E| format!("Failed to delete: {} ({})", Path, E))?;

	// Notify Cocoon so `onDidDeleteFiles` fires for extensions (GitLens, etc.)
	let FileURI =
		crate::IPC::URIComponents::FromFilePath::URL(std::path::Path::new(
			&Path,
		));

	dev_log!("vfs", "file:delete ok path={}", Path);

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$acceptDidDeleteFiles".to_string(),

			json!({ "files": [{ "uri": FileURI }] }),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"vfs",

					"warn: [FileDeleteNative] $acceptDidDeleteFiles notify \
					 failed: {:?}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Store::Discard::Ack(Store::Discard::Reason::New(
		"FileSystem:FileDeleteNative",
	))
}
