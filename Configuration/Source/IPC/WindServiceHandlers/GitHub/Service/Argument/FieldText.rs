//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Service::Argument::FieldText: string field lookup on a JSON object

/// Returns the string field `Key` of a JSON object, when present and a string.
pub(in crate::IPC::WindServiceHandlers::GitHub) fn Fn<'a>(Object: &'a Value, Key: &str) -> Option<&'a str> {
	Object.get(Key).and_then(Value::as_str)
}

use serde_json::Value;
