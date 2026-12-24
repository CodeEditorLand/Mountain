//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt: positional owned string

use serde_json::Value;

/// Returns an owned string at positional index `n`, or `""` when missing or
/// not a string.
pub fn Fn(p:&Value, n:usize) -> String {
	M!(p |> Key(n) |> Texted |> Or("") |> Genic)
}
