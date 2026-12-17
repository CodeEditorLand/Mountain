//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileDeleteNative
//!
//! ## What this is
//!
//! Wire method `file:delete`: removes a file, empty directory or (with
//! `{recursive: true}`) a directory tree, then notifies Cocoon
//! `$acceptDidDeleteFiles` from a spawned task so `onDidDeleteFiles` fires;
//! `useTrash` is accepted but not yet implemented.
//!
//! ## What it refuses
//!
//! - Missing path: `"Missing file path"`; delete failures:
//!   `"Failed to delete: <path> (<error>)"`.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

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

	let PathBuf = std::path::Path::new(&Path);

	if PathBuf.is_dir() {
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
	let FileURI = format!("file://{}", Path);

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

	Ok(Value::Null)
}
