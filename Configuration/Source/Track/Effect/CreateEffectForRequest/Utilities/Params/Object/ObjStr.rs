//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Object::ObjStr: object string field

use serde_json::Value;

/// Returns the string field `key`, or `""` when missing or not a string.
pub fn Fn<'a>(p:&'a Value, key:&str) -> &'a str {
	M!(p |> Key(key) |> Texted |> Or(""))
}
