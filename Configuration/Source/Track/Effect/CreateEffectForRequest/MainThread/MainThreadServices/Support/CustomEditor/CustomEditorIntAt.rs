//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::CustomEditor::CustomEditorIntAt: relay integer reader

use serde_json::Value;

use super::CustomEditorParameterAt::Fn as CustomEditorParameterAt;

/// Reads a custom-editor relay argument as an integer.
pub(crate) fn Fn(Parameters:&Value, Index:usize, Key:&str) -> i64 {
	match CustomEditorParameterAt(Parameters, Index, Key) {
		Value::Number(Number) => {
			Number
				.as_i64()
				.or_else(|| Number.as_f64().map(|Value| Value as i64))
				.unwrap_or(0)
		},

		Value::String(Text) => Text.parse::<i64>().unwrap_or(0),

		_ => 0,
	}
}
