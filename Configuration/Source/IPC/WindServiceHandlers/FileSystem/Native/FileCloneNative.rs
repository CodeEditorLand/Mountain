//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileCloneNative
//!
//! ## What this is
//!
//! Wire method `file:copy` / `file:cloneFile`: creates the target parent
//! directory, `tokio::fs::copy`s the file (content only, no xattrs/acls), then
//! notifies Cocoon `$acceptDidCreateFiles` from a spawned task.
//!
//! ## What it refuses
//!
//! - Missing paths: error strings; directory or copy failures: formatted
//!   errors.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Source =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing source path")?)?;

	let Target =
		extract_path_from_arg(Arguments.get(1).ok_or("Missing target path")?)?;

	// Ensure the target parent directory exists (VS Code local history creates
	// per-file history dirs that may not exist yet).
	match std::path::Path::new(&Target).parent() {
		Some(Parent) => {
			if !Parent.as_os_str().is_empty() {
				tokio::fs::create_dir_all(Parent).await.map_err(|E| {
					format!(
						"Failed to create target dir {}: {}",
						Parent.display(),
						E
					)
				})?;
			}
		},

		None => {},
	}

	tokio::fs::copy(&Source, &Target).await.map_err(|E| {
		format!("Failed to clone: {} -> {} ({})", Source, Target, E)
	})?;

	// Notify Cocoon so `onDidCreateFiles` fires for the newly copied file.
	let NewURI = format!("file://{}", Target);

	dev_log!("vfs", "file:clone ok {} -> {}", Source, Target);

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptDidCreateFiles".to_string(),
			json!({ "files": [{ "uri": NewURI }] }),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"vfs",
					"warn: [FileCloneNative] $acceptDidCreateFiles notify \
					 failed: {:?}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Ok(Value::Null)
}
