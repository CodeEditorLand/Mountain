//! # CreateEffectForRequest::LanguageFeatures::Support::Shapes::HierarchyItemOf: hierarchy-item DTO builder
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: builds the hierarchy item DTO from either the
//!   positional `[handle, sessionId, itemId, token]` / `[handle, item]` shape
//!   or a named object, preserving the provider handle and any `uri` for
//!   lookup.
//!
//! ## Limits
//!
//! - Copies only the known hierarchy keys; other fields are dropped.

/// Builds the hierarchy item DTO from either the positional
/// `[handle, sessionId, itemId, token]` / `[handle, item]` shape or a named
/// object, preserving the provider handle and any `uri` for lookup.
pub fn Fn(Parameters:&Value) -> Value {

	let mut Item = serde_json::Map::new();

	let Keys = [
		"handle",

		"sessionId",

		"itemId",

		"uri",

		"resource",

		"_sessionId",

		"_itemId",
	];

	if let Some(Object) = Parameters.as_object() {
		for Key in Keys {
			if let Some(Value_) = Object.get(Key) {
				Item.insert(Key.to_string(), Value_.clone());
			}
		}

		if let Some(Inner) = Object.get("item").and_then(Value::as_object) {
			for Key in Keys {
				if let Some(Value_) = Inner.get(Key) {
					if !Item.contains_key(Key) {
						Item.insert(Key.to_string(), Value_.clone());
					}
				}
			}
		}
	} else if let Some(Array) = Parameters.as_array() {
		if let Some(Handle) = Array.first() {
			Item.insert("handle".to_string(), Handle.clone());
		}

		match Array.get(1) {
			Some(Value::Object(Inner)) => {
				for Key in Keys {
					if let Some(Value_) = Inner.get(Key) {
						if !Item.contains_key(Key) {
							Item.insert(Key.to_string(), Value_.clone());
						}
					}
				}
			},

			Some(SessionID) => {
				Item.insert("sessionId".to_string(), SessionID.clone());
			},

			None => {},
		}

		if !matches!(Array.get(1), Some(Value::Object(_))) {
			if let Some(ItemID) = Array.get(2) {
				Item.insert("itemId".to_string(), ItemID.clone());
			}
		}
	}

	Value::Object(Item)
}

use serde_json::Value;
