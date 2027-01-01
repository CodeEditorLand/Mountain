//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::HandleOf: tree child lookup helper

/// Reads a tree item's string handle.
pub(super) fn Fn(Item: &Value) -> String { M!(Owned(Item, "handle", "")) }

use serde_json::Value;
