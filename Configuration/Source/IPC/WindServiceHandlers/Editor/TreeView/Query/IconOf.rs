//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::IconOf: tree child lookup helper
//!

/// Reads a tree item's icon, accepting a string or a `{light, dark}` object.
pub(super) fn Fn(Item:&Value) -> String {
	match Item.get("icon") {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Object(Object)) => {
			Object
				.get("light")
				.or_else(|| Object.get("dark"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
