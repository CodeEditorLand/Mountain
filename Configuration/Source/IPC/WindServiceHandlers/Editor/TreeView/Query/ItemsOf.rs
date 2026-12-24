//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::ItemsOf: tree child lookup helper
//!

use serde_json::Value;

/// Extracts the tree items from a vanilla tuple reply or a legacy `{items}`
/// reply.
pub(super) fn Fn(Reply:&Value) -> Vec<Value> {
	match Reply {
		Value::Array(Items) => {
			match Items.first() {
				Some(Value::Array(Tuple)) => {
					Tuple.iter().skip(1).cloned().collect()
				},

				Some(Value::Object(_)) => Items.clone(),

				_ => Vec::new(),
			}
		},

		Value::Object(Object) => {
			Object
				.get("items")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => Vec::new(),
	}
}
