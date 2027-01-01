//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabGroupSnapshotDTO: vanilla IEditorTabGroupDTO wire shape

/// Vanilla `IEditorTabGroupDTO` wire shape.
pub(super) fn Fn(
	GroupID: &str,

	IsActive: bool,

	ViewColumn: i64,

	Tabs: &[TabSnapshot],
) -> Value {
	json!({
		"groupId": GroupID,
		"isActive": IsActive,
		"tabs": Tabs.iter().map(TabSnapshotDTO).collect::<Vec<Value>>(),
		"viewColumn": ViewColumn,
	})
}

use serde_json::{Value, json};

use super::{
	TabSnapshot::TabTabSnapshot as TabSnapshot,
	TabSnapshotDTO::Fn as TabSnapshotDTO,
};
