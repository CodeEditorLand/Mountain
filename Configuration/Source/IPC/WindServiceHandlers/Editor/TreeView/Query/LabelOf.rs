//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::LabelOf: tree child lookup helper
//!

use serde_json::Value;

/// Reads a tree item's label, accepting a string or a `{label}` object.
pub(super) fn Fn(Item:&Value) -> String {
	match Item.get("label") {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Object(Object)) => {
			Object
				.get("label")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}
