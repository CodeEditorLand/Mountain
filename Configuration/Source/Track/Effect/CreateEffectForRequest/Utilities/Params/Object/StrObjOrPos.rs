//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Object::StrObjOrPos: object or positional string

/// Returns the string at object field `key` when the input is an object,
/// otherwise at positional index `n`; `""` when missing.
pub fn Fn<'a>(p: &'a Value, key: &str, n: usize) -> &'a str {
	match p.as_object() {
		Some(obj) => {
			M!(obj |> Key(key) |> Texted |> Or(""))
		},

		None => M!(p |> Key(n) |> Texted |> Or("")),
	}
}

use serde_json::Value;
