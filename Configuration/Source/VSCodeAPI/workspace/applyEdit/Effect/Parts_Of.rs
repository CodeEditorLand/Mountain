//! # VSCodeAPI::workspace::applyEdit::Effect::Parts_Of: tile function

use serde_json::Value;
use serde_json::json;
use super::Uri_Of::Fn as Uri_Of;

/// Extracts `(uri, edits)` from JSON call arguments.
pub(super) fn Fn(Args:&Value) -> (String, Value) {
	match Args {
		Value::Array(Items) => {
			match Items.first() {
				Some(Value::Object(Object)) => {
					(
						Uri_Of(Object.get("uri")).unwrap_or_default(),
						Object
							.get("edits")
							.cloned()
							.unwrap_or_else(|| json!([])),
					)
				},

				Some(Value::String(URI)) => {
					(
						URI.clone(),
						Items.get(1).cloned().unwrap_or_else(|| json!([])),
					)
				},

				_ => (String::new(), json!([])),
			}
		},

		Value::Object(Object) => {
			(
				Uri_Of(Object.get("uri")).unwrap_or_default(),
				Object.get("edits").cloned().unwrap_or_else(|| json!([])),
			)
		},

		_ => (String::new(), json!([])),
	}
}
