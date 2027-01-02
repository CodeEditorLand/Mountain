//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileCloneNative: copies a file and notifies Cocoon that the target was created
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: runs the
//!   `$onWillRunFileOperation` copy participants for the target URI, copies
//!   `Arguments[0]` to `Arguments[1]` with `tokio::fs::copy`, creates the
//!   target parent directory, spawns `$acceptDidCreateFiles` and returns
//!   `null`.
//! - `MUST` create a non-empty target parent directory before copying
//!   (mechanism: `create_dir_all`).
//! - `MUST NOT` preserve xattrs or ACLs: content only (mechanism:
//!   `tokio::fs::copy`).
//! - Refuses missing paths, directory failures and copy failures with formatted
//!   `Err(String)` (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Notification runs in a spawned task; its failure is logged, not returned.
//! - The will-event request fails open (logged and swallowed) so a missing
//!   extension host never blocks the copy.
//! - Overwrites an existing target file and copies content rather than creating
//!   a link.

/// Copies a file and notifies Cocoon that the target was created.
///
/// # Errors
///
/// Returns `Err(String)` when a path argument is missing, the target parent
/// directory cannot be created, or `tokio::fs::copy` fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Source =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing source path")?)?;

	let Target =
		extract_path_from_arg(Arguments.get(1).ok_or("Missing target path")?)?;

	let NewURI = crate::VSCode::base::common::uri::URI::file::URL::Fn(
		std::path::Path::new(&Target),
	);

	// FileOperation.COPY = 3; the ext host fires `onWillCreateFiles` for it.
	let _Participants = RunTime
		.Environment
		.RunWillFileOperation(3, vec![json!({ "uri": NewURI.clone() })])
		.await;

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
	dev_log!("vfs", "file:clone ok {} -> {}", Source, Target);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendNotification::Fn(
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileCloneNative",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn as extract_path_from_arg,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
