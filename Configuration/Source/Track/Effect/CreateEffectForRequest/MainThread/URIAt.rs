//! # CreateEffectForRequest::MainThread::URIAt: positional URI argument reader
//!
//! ## Contract
//!
//! - `Fn(&Value, usize) -> String`: reads the URI argument at `Index` as text
//!   through `URIText::Fn`.
//!
//! ## Limits
//!
//! - A missing argument is read as `null` and yields an empty string.

/// Reads the URI argument at `Index` as text.
pub fn Fn(Parameters: &Value, Index: usize) -> String {
	URIText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

use serde_json::Value;

use super::URIText::Fn as URIText;
