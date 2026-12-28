//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Shape::EnsureArray: array coercion

/// Returns the value unchanged when it is a JSON array; wraps any other value
/// in a one-element array.
pub fn Fn(p:&Value) -> Value {

	if p.is_array() { p.clone() } else { json!([p.clone()]) }
}

use serde_json::{Value, json};
