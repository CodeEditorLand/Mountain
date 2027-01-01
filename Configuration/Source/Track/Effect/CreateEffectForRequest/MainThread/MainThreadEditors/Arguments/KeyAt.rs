//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Arguments::KeyAt: positional text reader

/// Reads the positional argument at `Index` as text.
pub fn Fn(Parameters: &Value, Index: usize) -> String {
	super::KeyText::Fn(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

use serde_json::Value;
