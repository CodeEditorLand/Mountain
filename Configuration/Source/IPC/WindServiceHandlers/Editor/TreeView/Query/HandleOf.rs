//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::HandleOf: tree child lookup helper
//!

use serde_json::Value;

/// Reads a tree item's string handle.
pub(super) fn Fn(Item:&Value) -> String {
	Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string()
}
