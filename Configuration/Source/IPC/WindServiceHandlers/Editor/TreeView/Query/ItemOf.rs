//! # LibraryMountain::IPC::WindServiceHandlers::Editor::TreeView::Query::ItemOf: tree child lookup helper

/// Normalises one tree item to the wire shape the Sky renderer consumes while
/// keeping every extra field the ext-host provider returned.
pub(super) fn Fn(Item:&Value) -> Value {

	let mut Object = match Item {
		Value::Object(Map) => Map.clone(),

		_ => serde_json::Map::new(),
	};

	let _ =
		Object.insert("handle".to_string(), json!(super::HandleOf::Fn(Item)));

	let _ = Object.insert(
		"isCollapsed".to_string(),

		json!(super::IsCollapsedOf::Fn(Item)),
	);

	// Flatten a `{light, dark}` icon pair to the string Sky's renderer reads;
	// other icon spellings pass through.
	if Object.contains_key("icon") {
		let _ =
			Object.insert("icon".to_string(), json!(super::IconOf::Fn(Item)));
	}

	// Keep a vanilla string or `{label, highlights}` label intact; only a
	// missing/unknown label falls back to the normalised string.
	if !matches!(
		Object.get("label"),

		Some(Value::String(_)) | Some(Value::Object(_))
	) {
		let _ =
			Object.insert("label".to_string(), json!(super::LabelOf::Fn(Item)));
	}

	// Synthesize the vanilla `collapsibleState` for legacy `{isCollapsed}`
	// replies so consumers that read only the vanilla field agree.
	if !Object.contains_key("collapsibleState") {
		let _ = Object.insert(
			"collapsibleState".to_string(),

			json!(if super::IsCollapsedOf::Fn(Item) { 1 } else { 0 }),
		);
	}

	Value::Object(Object)
}

use serde_json::{Value, json};
