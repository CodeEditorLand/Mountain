//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params::Object::ObjF64: object float field

/// Returns the floating-point field `key` when present and numeric, otherwise
/// `None`.
pub fn Fn(p: &Value, key: &str) -> Option<f64> { M!(Option_Float(p, key)) }

use serde_json::Value;
