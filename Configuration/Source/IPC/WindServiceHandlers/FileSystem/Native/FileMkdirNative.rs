//! # Mountain::IPC::WindServiceHandlers::FileSystem::Native::FileMkdirNative
//!
//! ## What this is
//!
//! Wire method `file:mkdir`: `create_dir_all` (recursive, matching the Electron
//! default VS Code expects), then notifies Cocoon `$acceptDidCreateFiles` from
//! a spawned task.
//!
//! ## What it refuses
//!
//! - Missing path or mkdir failures: `"Failed to mkdir: <path> (<error>)"`.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Path = extract_path_from_arg(
		Arguments.get(0).ok_or("Missing directory path")?,
	)?;

	tokio::fs::create_dir_all(&Path)
		.await
		.map_err(|E| format!("Failed to mkdir: {} ({})", Path, E))?;

	dev_log!("vfs", "file:mkdir ok path={}", Path);

	let FileURI = format!("file://{}", Path);

	tokio::spawn(async move {
		match crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$acceptDidCreateFiles".to_string(),
			json!({ "files": [{ "uri": FileURI }] }),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"vfs",
					"warn: [FileMkdirNative] $acceptDidCreateFiles notify \
					 failed: {:?}",
					Error
				);
			},

			Ok(_) => {},
		}
	});

	Ok(Value::Null)
}
