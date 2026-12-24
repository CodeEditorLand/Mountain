//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabSnapshotDto: vanilla ITabDto wire shape
//!
use serde_json::{Value, json};
use super::TabSnapshot::Struct as TabSnapshot;

/// Vanilla `ITabDto` wire shape. `input` is forwarded verbatim when present;
/// legacy snapshots without one keep `uri` so Cocoon can infer a text input.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(Tab:&TabSnapshot) -> Value {
	let mut Dto = json!({
		"id": Tab.Id,
		"isActive": Tab.IsActive,
		"isDirty": Tab.IsDirty,
		"isPinned": Tab.IsPinned,
		"isPreview": Tab.IsPreview,
		"label": Tab.Label,
		"uri": Tab.Uri,
	});

	if let Some(Input) = &Tab.Input {
		Dto["input"] = Input.clone();
	}

	Dto
}
