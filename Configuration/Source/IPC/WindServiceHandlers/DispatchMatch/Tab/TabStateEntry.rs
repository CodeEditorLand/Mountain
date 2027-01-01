//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabStateEntry: mirror one tab into State.Tabs

/// Mirrors one tab into `State.Tabs` (the legacy `active`/`dirty`/`pinned`
/// keys plus `preview`, the stable id and the resolved `input` descriptor
/// when Sky sent one).
pub(super) fn Fn(Tab: &TabSnapshot, GroupID: &str, Index: usize) -> Value {
	let mut Entry = json!({
		"active": Tab.IsActive,
		"dirty": Tab.IsDirty,
		"groupId": GroupID,
		"id": Tab.ID,
		"index": Index,
		"label": Tab.Label,
		"pinned": Tab.IsPinned,
		"preview": Tab.IsPreview,
		"uri": Tab.URI,
	});

	if let Some(Input) = &Tab.Input {
		Entry["input"] = Input.clone();
	}

	Entry
}

use serde_json::{Value, json};

use super::TabSnapshot::TabTabSnapshot as TabSnapshot;
