//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Text::StrAt: positional string

/// Returns the string at positional index `n`, or `""` when missing or not a
/// string.
pub fn Fn(p: &Value, n: usize) -> &str { M!(p |> Key(n) |> Texted |> Or("")) }

use serde_json::Value;
