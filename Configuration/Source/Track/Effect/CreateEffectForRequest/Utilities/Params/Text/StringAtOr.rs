//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAtOr: positional string with default

use serde_json::Value;

/// Returns the string at positional index `n`, or `default` when missing or
/// not a string.
pub fn Fn(p:&Value, n:usize, default:&str) -> String {
	M!(p |> Key(n) |> Texted |> Or(default) |> Genic)
}
