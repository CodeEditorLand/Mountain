//! # CreateEffectForRequest::MainThread::UriAt: positional URI argument reader
//!
//! ## Contract
//!
//! - `Fn(&Value, usize) -> String`: reads the URI argument at `Index` as text
//!   through `UriText::Fn`.
//!
//! ## Limits
//!
//! - A missing argument is read as `null` and yields an empty string.

/// Reads the URI argument at `Index` as text.
pub fn Fn(Parameters:&Value, Index:usize) -> String {
	UriText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

use serde_json::Value;

use super::UriText::Fn as UriText;
