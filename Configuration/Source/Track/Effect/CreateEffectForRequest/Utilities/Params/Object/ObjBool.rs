//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Object::ObjBool: object boolean field

/// Returns the boolean field `key`, or `false` when missing or not a boolean.
pub fn Fn(p: &Value, key: &str) -> bool {
	M!(p |> Key(key) |> Flagged |> Or(false))
}

use serde_json::Value;
