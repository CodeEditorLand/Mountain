//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Value::ObjVal: object field value

use serde_json::Value;

/// Returns a clone of the field `key`, or `Null` when missing.
pub fn Fn(p:&Value, key:&str) -> Value {
	M!(p |> Key(key) |> Clone |> Null)
}
