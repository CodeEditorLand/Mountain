//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileMkdirNative: creates a directory tree and notifies Cocoon that it was created
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: runs the
//!   `$onWillRunFileOperation` create participants for the target URI, creates
//!   `Arguments[0]` through the typed local file-operation port (recursively),
//!   spawns `$acceptDidCreateFiles` and returns `null`.
//! - `MUST` create recursively (mechanism: `create_dir_all`).
//! - Refuses a missing path (`"Missing directory path"`) and mkdir failures
//!   (`"Failed to mkdir: <path> (<error>)"`) as `Err(String)` (mechanism:
//!   `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - No `recursive` flag is read: every call is recursive.
//! - Notification runs in a spawned task; its failure is logged, not returned.
//! - The will-event request fails open (logged and swallowed) so a missing
//!   extension host never blocks directory creation.

/// Creates a directory tree and notifies Cocoon that it was created.
///
/// # Errors
///
/// Returns `Err(String)` when the path argument is missing or
/// `create_dir_all` fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Path = extract_path_from_arg(
		Arguments.get(0).ok_or("Missing directory path")?,
	)?;

	let FileURI = crate::VSCode::base::common::uri::URI::file::URL::Fn(
		std::path::Path::new(&Path),
	);

	let _Participants = RunTime
		.Environment
		.RunWillFileOperation(0, vec![json!({ "uri": FileURI.clone() })])
		.await;

	Async::Adapter::New(Local::PortLocal::New())
		.Create_Directory(std::path::Path::new(&Path), true)
		.await
		.map_err(|E| format!("Failed to mkdir: {} ({})", Path, E))?;

	dev_log!("vfs", "file:mkdir ok path={}", Path);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendNotification::Fn(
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileMkdirNative",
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
