//! # CreateEffectForRequest::MainThread::Utilities::KeyAt: positional text reader

/// Reads the positional argument at `Index` as text.
pub fn Fn(Parameters: &Value, Index: usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

use serde_json::Value;

use super::KeyText::Fn as KeyText;
