//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::CustomEditor::CustomEditorParameterAt: relay argument reader

use serde_json::Value;

/// Reads a custom-editor relay argument by array position or named key.
pub(crate) fn Fn(Parameters:&Value, Index:usize, Key:&str) -> Value {
	let Source = match Parameters {
		Value::Object(Object) => {
			Object
				.get("args")
				.filter(|Value| Value.is_array())
				.or_else(|| {
					Object.get("parameters").filter(|Value| Value.is_array())
				})
				.unwrap_or(Parameters)
		},

		_ => Parameters,
	};

	match Source {
		Value::Array(Items) => Items.get(Index).cloned().unwrap_or(Value::Null),

		Value::Object(Object) => {
			Object.get(Key).cloned().unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}
}
