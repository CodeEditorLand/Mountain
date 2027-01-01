//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Arguments::ArgAt: positional or named argument reader

/// Reads a positional or named argument from the effect parameters.
pub fn Fn(Parameters: &Value, Index: usize, Name: &str) -> Value {
	if let Some(Array) = Parameters.as_array() {
		return Array.get(Index).cloned().unwrap_or(Value::Null);
	}

	if let Some(Object) = Parameters.as_object() {
		if let Some(Found) = Object.get(Name) {
			return Found.clone();
		}
	}

	Value::Null
}

use serde_json::Value;
