//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::IsCollapsedOf: tree child lookup helper
//!

use serde_json::Value;

/// Reads a tree item's collapsed state from `isCollapsed` or the vanilla
/// `collapsibleState` (1 = collapsed).
pub(super) fn Fn(Item:&Value) -> bool {
	if let Some(Collapsed) = Item.get("isCollapsed").and_then(Value::as_bool) {
		return Collapsed;
	}

	Item.get("collapsibleState").and_then(Value::as_u64) == Some(1)
}
