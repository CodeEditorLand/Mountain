//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::HandleOf: tree child lookup helper
//!

/// Reads a tree item's string handle.
pub(super) fn Fn(Item:&Value) -> String {
	Item.get("handle").and_then(Value::as_str).unwrap_or("").to_string()
}

use serde_json::Value;
