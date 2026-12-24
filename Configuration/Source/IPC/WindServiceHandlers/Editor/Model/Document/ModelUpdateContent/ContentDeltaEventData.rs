//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::ContentDeltaEventData: incremental model event
//!

/// Builds the `$acceptModelChanged` body for an incremental delta.
///
/// The change list is forwarded as 1-based Monaco ranges; `content` is
/// deliberately absent so Cocoon applies the edits against its own copy
/// instead of replacing the whole document.
pub(crate) fn Fn(
	Changes:Value,

	Version:i64,

	IsDirty:bool,
) -> Value {
	json!({
		"changes": Changes,
		"isDirty": IsDirty,
		"versionId": Version,
	})
}

use serde_json::{Value, json};
