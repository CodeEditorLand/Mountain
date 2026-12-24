//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::ContentReplacedEventData: full-content model event
//!

/// Builds the `$acceptModelChanged` body for a full-content replace.
///
/// `IsDirty` is the stored document's flag, never a literal: a document
/// that is clean again (an undo back to the saved state) has to reach
/// Cocoon as clean, or every `document.isDirty` read in an extension
/// reports the wrong state.
pub(crate) fn Fn(
	Content:&str,

	Version:i64,

	IsDirty:bool,
) -> Value {
	json!({
		"changes": [],
		"content": Content,
		"isDirty": IsDirty,
		"versionId": Version,
	})
}

use serde_json::{Value, json};
