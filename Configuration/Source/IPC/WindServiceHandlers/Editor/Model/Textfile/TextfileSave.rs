//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Textfile::TextfileSave: acknowledge a text-file save
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `textFile:save`; resolves the resource path, stats the file, notifies
//!   Cocoon `$acceptModelSaved`, and returns an `IStat`-shaped object.
//! - Refuses a missing resource argument, an unextractable path, an empty path
//!   and a failed post-stat by returning an error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not write the file; `TextfileWrite` owns the write.
//! - Ignores the notification result and passes the raw
//!   `ResourceArg.to_string()` rendering as the `uri` field. Under
//!   `ReactorBestEffort` the notification is submitted to the bounded
//!   best-effort proactor through `Shared::Utilities::ReactorNotify::Notify`
//!   (non-accepted outcomes logged with their bounded detail and kind); with
//!   the feature off the original direct `SendNotification::Fn` call is
//!   preserved.

/// Stats a saved text file and returns its `IStat`-shaped metadata.
///
/// # Errors
///
/// Returns an error string when the resource argument is missing or its path
/// cannot be extracted or is empty, or when the post-save stat fails.
pub async fn Fn(
	_runtime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let ResourceArg = Arguments
		.first()
		.ok_or("textFile:save requires a resource argument")?;

	let URI = ResourceArg.to_string();

	let Path = M!(extract_path_from_arg(ResourceArg) |> Context("textFile:save bad resource"))?;

	dev_log!("vfs", "textFile:save path={:?}", Path);

	if Path.is_empty() {
		return Err("textFile:save: empty path after extraction".to_string());
	}

	match tokio::fs::metadata(&Path).await {
		Ok(Meta) => {
			// Notify Cocoon that the model on disk matches the editor buffer,
			// firing `onDidSaveTextDocument` for extensions.
			#[cfg(feature = "ReactorBestEffort")]
			crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
				"cocoon-main",

				"$acceptModelSaved",

				json!({ "uri": URI }),
			);

			#[cfg(not(feature = "ReactorBestEffort"))]
			let _ = Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),

				"$acceptModelSaved".to_string(),

				json!({ "uri": URI }),
			);

			Ok(metadata_to_istat(&Meta))
		},

		// Propagate stat failure - returning Ok(Null) causes
		// TextFileEditorModel to call .mtime on null → TypeError, flipping the
		// document to conflict state even though the write succeeded.
		Err(E) => {
			Err(format!("textFile:save post-stat failed for {}: {}", Path, E))
		},
	}
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::{
		Path::PathExtraction::Fn::Fn as extract_path_from_arg,
		Wire::MetadataEncoding::Fn as metadata_to_istat,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
