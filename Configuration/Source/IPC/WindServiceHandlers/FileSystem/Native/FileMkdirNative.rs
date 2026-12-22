//! # LibraryMountain::IPC::WindServiceHandlers::FileSystem::Native::FileMkdirNative
//!
//! ## Contract
//!
//! - `Fn(Arguments) -> Result<Value, String>`: creates `Arguments[0]` with
//!   `tokio::fs::create_dir_all`, spawns `$acceptDidCreateFiles` and returns
//!   `null`.
//! - `MUST` create recursively (mechanism: `create_dir_all`).
//! - Refuses a missing path (`"Missing directory path"`) and mkdir failures
//!   (`"Failed to mkdir: <path> (<error>)"`) as `Err(String)` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - No `recursive` flag is read: every call is recursive.
//! - Notification runs in a spawned task; its failure is logged, not returned.

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Utilities::PathExtraction::Fn as extract_path_from_arg,
	dev_log,
};

/// Creates a directory tree and notifies Cocoon that it was created.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or
/// `create_dir_all` fails.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Path = extract_path_from_arg(
		Arguments.get(0).ok_or("Missing directory path")?,
	)?;

	tokio::fs::create_dir_all(&Path)
		.await
		.map_err(|E| format!("Failed to mkdir: {} ({})", Path, E))?;

	dev_log!("vfs", "file:mkdir ok path={}", Path);

	let FileURI =
		crate::IPC::URIComponents::FromFilePath::URL(std::path::Path::new(
			&Path,
		));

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

	Store::Discard::Ack(Store::Discard::Reason::New(
		"FileSystem:FileMkdirNative",
	))
}
