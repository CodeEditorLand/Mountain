//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabSnapshotDTO: vanilla ITabDTO wire shape

/// Vanilla `ITabDTO` wire shape. `input` is forwarded verbatim when present;
/// legacy snapshots without one keep `uri` so Cocoon can infer a text input.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	Tab: &TabSnapshot,
) -> Value {
	let mut DTO = json!({
		"id": Tab.ID,
		"isActive": Tab.IsActive,
		"isDirty": Tab.IsDirty,
		"isPinned": Tab.IsPinned,
		"isPreview": Tab.IsPreview,
		"label": Tab.Label,
		"uri": Tab.URI,
	});

	if let Some(Input) = &Tab.Input {
		DTO["input"] = Input.clone();
	}

	DTO
}

use serde_json::{Value, json};

use super::TabSnapshot::TabTabSnapshot as TabSnapshot;
