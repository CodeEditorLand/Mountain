//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabGroupSnapshotDto: vanilla IEditorTabGroupDto wire shape

/// Vanilla `IEditorTabGroupDto` wire shape.
pub(super) fn Fn(
	GroupID:&str,

	IsActive:bool,

	ViewColumn:i64,

	Tabs:&[TabSnapshot],
) -> Value {
	json!({
		"groupId": GroupID,
		"isActive": IsActive,
		"tabs": Tabs.iter().map(TabSnapshotDto).collect::<Vec<Value>>(),
		"viewColumn": ViewColumn,
	})
}

use serde_json::{Value, json};

use super::{
	TabSnapshot::Struct as TabSnapshot,
	TabSnapshotDto::Fn as TabSnapshotDto,
};
