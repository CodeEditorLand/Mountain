//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::IsCollapsedOf: tree child lookup helper

/// Reads a tree item's collapsed state from `isCollapsed` or the vanilla
/// `collapsibleState` (1 = collapsed).
pub(super) fn Fn(Item: &Value) -> bool {
	if let Some(Collapsed) = M!(Item |> Key("isCollapsed") |> Flagged) {
		return Collapsed;
	}

	M!(Item |> Key("collapsibleState") |> Numbered) == Some(1)
}

use serde_json::Value;
