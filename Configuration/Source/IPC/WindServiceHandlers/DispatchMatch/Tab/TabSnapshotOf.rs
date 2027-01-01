//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TabSnapshotOf: read one tab snapshot

/// Reads one tab from either the normalized snapshot shape (`isActive`, ...)
/// or the legacy `State.Tabs` shape (`active`, ...).
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	Tab: &Value,
) -> TabSnapshot {
	let Flag = |New: &str, Old: &str| {
		Tab.get(New)
			.or_else(|| Tab.get(Old))
			.and_then(Value::as_bool)
			.unwrap_or(false)
	};

	TabSnapshot {
		ID: Tab.get("id").and_then(Value::as_str).unwrap_or("").to_string(),

		Label: Tab
			.get("label")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		URI: Tab.get("uri").and_then(Value::as_str).unwrap_or("").to_string(),

		IsActive: Flag("isActive", "active"),

		IsDirty: Flag("isDirty", "dirty"),

		IsPinned: Flag("isPinned", "pinned"),

		IsPreview: Flag("isPreview", "preview"),

		Input: Tab.get("input").filter(|Input| !Input.is_null()).cloned(),
	}
}

use serde_json::Value;

use super::TabSnapshot::TabTabSnapshot as TabSnapshot;
