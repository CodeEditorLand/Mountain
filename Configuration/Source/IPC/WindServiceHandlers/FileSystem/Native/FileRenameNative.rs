//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileRenameNative
//!
//! ## What this is
//!
//! Wire method `file:move` / `file:rename`: `tokio::fs::rename`, then notifies
//! Cocoon `$acceptDidRenameFiles` from a spawned task so `onDidRenameFiles`
//! fires for extensions (GitLens, etc.).
//!
//! ## What it refuses
//!
//! - Missing paths: error strings; rename failures:
//!   `"Failed to rename: <src> -> <dst> (<error>)"`.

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

	tokio::fs::rename(&Source, &Target).await.map_err(|E| {
		format!("Failed to rename: {} -> {} ({})", Source, Target, E)
	})?;

	// Notify Cocoon so `onDidRenameFiles` fires for extensions (GitLens, etc.)
	let OldURI = format!("file://{}", Source);

	let NewURI = format!("file://{}", Target);

	dev_log!("vfs", "file:rename ok {} -> {}", Source, Target);

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptDidRenameFiles".to_string(),
			json!({ "files": [{ "oldUri": OldURI, "newUri": NewURI }] }),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"vfs",
					"warn: [FileRenameNative] $acceptDidRenameFiles notify \
					 failed: {:?}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Ok(Value::Null)
}
