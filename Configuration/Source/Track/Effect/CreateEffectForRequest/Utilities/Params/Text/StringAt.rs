//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StringAt: positional owned string

/// Returns an owned string at positional index `n`, or `""` when missing or
/// not a string.
pub fn Fn(p: &Value, n: usize) -> String {
	M!(p |> Key(n) |> Texted |> Or("") |> Genic)
}

use serde_json::Value;
