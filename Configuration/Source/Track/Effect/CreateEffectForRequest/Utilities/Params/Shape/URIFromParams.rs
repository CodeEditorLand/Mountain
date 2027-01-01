//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape::URIFromParams: URI parameter extraction

/// Extracts a URI parameter that may arrive as `[uri]`, `{uri: ...}`, or
/// bare; returns the input when no `uri` key is present.
pub fn Fn(p: &Value) -> Value {
	if p.is_array() {
		M!(p |> Key(0) |> Clone |> Null)
	} else {
		M!(p |> Key("uri") |> Clone |> Or(p.clone()))
	}
}

use serde_json::Value;
