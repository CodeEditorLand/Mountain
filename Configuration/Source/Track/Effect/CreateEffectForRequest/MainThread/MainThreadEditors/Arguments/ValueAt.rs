//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Arguments::ValueAt: positional value reader

/// Reads the positional argument at `Index` as an owned value.
pub fn Fn(Parameters: &Value, Index: usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

use serde_json::Value;
