//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Textfile::TextfileWrite: write a text file to disk
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `textFile:write`; writes the supplied text to disk without touching the
//!   document registry, spawns a `$acceptModelSaved` notification to Cocoon,
//!   and returns `null`.
//! - `MUST` treat a missing or non-string content argument as an empty string
//!   (mechanism: `M!`/`Or("")`).
//! - Refuses a missing or non-string path by returning `"textFile:write
//!   requires path as first argument"` and a write failure by returning
//!   `"textFile:write failed: ..."` (mechanism: `M!`/`Require` and `Result`).
//!
//! ## Limits
//!
//! - Does not wait for the Cocoon notification; notification failures are
//!   logged and do not fail the write.
//! - Builds the notification URI as a canonical `file://` URL of the path argument
//!   (Windows drive paths become `file:///C:/...`).

/// Writes text to disk and notifies Cocoon that the model was saved.
///
/// # Errors
///
/// Returns an error string when the path argument is missing or not a string,
/// or when the write fails.
pub async fn Fn(
	_runtime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Path = M!(
		Arguments
			|> First
			|> Texted
			|> Require("textFile:write requires path as first argument")
	)?
	.to_string();

	let Content = M!(Arguments |> Key(1) |> Texted |> Or("") |> Genic);

	M!(tokio::fs::write(&Path, Content.as_bytes())
		.await
		|> Context("textFile:write failed"))?;

	dev_log!("vfs", "textFile:write ok path={} bytes={}", Path, Content.len());

	// Notify Cocoon that the model on disk now matches the editor buffer,
	// firing `onDidSaveTextDocument` for all subscribed extensions
	// (format-on-save, organize-imports, save listeners, etc.).
	// Fire-and-forget: the write is already complete; a Vine failure here
	// must not cause the save IPC call to fail from the workbench's
	// perspective.
	let FileURI = crate::VSCode::base::common::uri::URI::file::URL::Fn(
		std::path::Path::new(&Path),
	);

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			match Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptModelSaved".to_string(),
				json!({ "uri": FileURI }),
			)
			.await
			{
				Err(Error) => {
					dev_log!(
						"vfs",
						"warn: [TextfileWrite] $acceptModelSaved notify failed: \
					 {}",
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
			"IPC:TextfileWrite",
		),
	)
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
