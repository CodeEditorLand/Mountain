//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileDeleteNative: deletes a file or directory and notifies Cocoon that it was removed
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: runs the
//!   `$onWillRunFileOperation` delete participants for the target URI, deletes
//!   `Arguments[0]` (file, empty directory, or directory tree when
//!   `Arguments[1].recursive` is `true`), spawns `$acceptDidDeleteFiles` and
//!   returns `null`.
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
//! - The will-event request fails open (logged and swallowed) so a missing
//!   extension host never blocks deletion.

/// Deletes a file or directory and notifies Cocoon that it was removed.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or the delete
/// fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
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

	// Notify Cocoon so `onWillDeleteFiles` participants run before the delete.
	let FileURI = crate::VSCode::base::common::uri::URI::file::URL::Fn(
		std::path::Path::new(&Path),
	);

	let _Participants = RunTime
		.Environment
		.RunWillFileOperation(1, vec![json!({ "uri": FileURI.clone() })])
		.await;

	Async::Adapter::New(Local::PortLocal::New())
		.Delete(std::path::Path::new(&Path), Recursive)
		.await
		.map_err(|E| format!("Failed to delete: {} ({})", Path, E))?;

	// Notify Cocoon so `onDidDeleteFiles` fires for extensions (GitLens, etc.)
	dev_log!("vfs", "file:delete ok path={}", Path);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendNotification::Fn(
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileDeleteNative",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
