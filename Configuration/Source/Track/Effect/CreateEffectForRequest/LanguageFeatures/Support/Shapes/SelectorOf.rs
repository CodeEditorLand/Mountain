//! # CreateEffectForRequest::LanguageFeatures::Support::Shapes::SelectorOf: selector normaliser
//!
//! ## Contract
//!
//! - `Fn(Value) -> Value`: normalises a selector value into the shape
//!   `ProviderLookup` matches (`null` -> `"*"`, string -> `[{ "language": ...
//!   }]`).
//!
//! ## Limits
//!
//! - Leaves non-null, non-string values unchanged.

/// Normalises a selector value into the shape `ProviderLookup` matches.
pub fn Fn(Raw: Value) -> Value {
	match Raw {
		Value::Null => json!("*"),

		Value::String(Text) => json!([{ "language": Text }]),

		Other => Other,
	}
}

use serde_json::{Value, json};
