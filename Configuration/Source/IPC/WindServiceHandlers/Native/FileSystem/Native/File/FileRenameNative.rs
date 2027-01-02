//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::File::FileRenameNative: renames a path and notifies Cocoon that it was renamed
//!
//! ## Contract
//!
//! - `Fn(RunTime, Arguments) -> Result<Value, String>`: runs the
//!   `$onWillRunFileOperation` move participants for the source/target URIs,
//!   renames `Arguments[0]` to `Arguments[1]` through the typed local
//!   file-operation port, spawns `$acceptDidRenameFiles` and returns `null`.
//! - Refuses missing paths and rename failures with `"Failed to rename:
//!   <source> -> <target> (<error>)"` (mechanism: `ok_or`/`map_err`).
//!
//! ## Limits
//!
//! - Notification runs in a spawned task; its failure is logged, not returned.
//! - The will-event request fails open (logged and swallowed) so a missing
//!   extension host never blocks the rename.
//! - Does not create missing parent directories; overwrite semantics belong to
//!   the port's local `Rename` operation.

/// Renames a path and notifies Cocoon that it was renamed.
///
/// # Errors
///
/// Returns `Err(String)` when a path argument is missing or the rename fails.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Source =
		extract_path_from_arg(Arguments.get(0).ok_or("Missing source path")?)?;

	let Target =
		extract_path_from_arg(Arguments.get(1).ok_or("Missing target path")?)?;

	let OldURI = crate::VSCode::base::common::uri::URI::file::URL::Fn(
		std::path::Path::new(&Source),
	);

	let NewURI = crate::VSCode::base::common::uri::URI::file::URL::Fn(
		std::path::Path::new(&Target),
	);

	let _Participants = RunTime
		.Environment
		.RunWillFileOperation(
			2,
			vec![json!({ "newUri": NewURI.clone(), "oldUri": OldURI.clone() })],
		)
		.await;

	Async::Adapter::New(Local::PortLocal::New())
		.Rename(
			std::path::Path::new(&Source),
			std::path::Path::new(&Target),
			true,
		)
		.await
		.map_err(|E| {
			format!("Failed to rename: {} -> {} ({})", Source, Target, E)
		})?;

	// Notify Cocoon so `onDidRenameFiles` fires for extensions (GitLens, etc.)
	dev_log!("vfs", "file:rename ok {} -> {}", Source, Target);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptDidRenameFiles".to_string(),
				json!({ "files": [{ "newUri": NewURI, "oldUri": OldURI }] }),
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"FileSystem:FileRenameNative",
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
