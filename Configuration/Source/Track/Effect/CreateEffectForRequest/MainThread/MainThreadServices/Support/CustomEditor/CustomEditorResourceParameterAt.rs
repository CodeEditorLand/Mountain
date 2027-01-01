//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::CustomEditor::CustomEditorResourceParameterAt: relay resource reader

/// Reads a custom-editor resource argument (`resource`, `resourceComponents` or
/// `uri`) by array position or named key.
pub(crate) fn Fn(Parameters: &Value, Index: usize) -> Value {
	for Key in ["resource", "resourceComponents", "uri"] {
		let Candidate = CustomEditorParameterAt(Parameters, Index, Key);

		if !Candidate.is_null() {
			return Candidate;
		}
	}

	Value::Null
}

use serde_json::Value;

use super::CustomEditorParameterAt::Fn as CustomEditorParameterAt;
