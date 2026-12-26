//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::Resources::ResourceKey: chat resource key

/// Returns the registry key for one provided chat resource (URI first, then
/// name, then id); `None` when the value is not a resource record.
pub(in super::super) fn Fn(Item:&Value) -> Option<String> {

	let Key = Item
		.get("uri")
		.or_else(|| Item.get("URI"))
		.map(KeyText)
		.or_else(|| Item.get("name").or_else(|| Item.get("Name")).map(KeyText))
		.or_else(|| Item.get("id").map(KeyText))
		.unwrap_or_default();

	if Key.is_empty() { None } else { Some(Key) }
}

use serde_json::Value;

use super::super::super::super::Utilities::KeyText::Fn as KeyText;
