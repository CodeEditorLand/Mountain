//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::IsTruthy: JavaScript-style truthiness

/// JavaScript-style truthiness for a bare context key.
pub(super) fn Fn(ContextValue: Option<&Value>) -> bool {
	match ContextValue {
		None | Some(Value::Null) => false,

		Some(Value::Bool(Flag)) => *Flag,

		Some(Value::String(Text)) => !Text.is_empty(),

		Some(Value::Number(Number)) => {
			Number.as_f64().is_some_and(|N| N != 0.0)
		},

		Some(Value::Array(_)) | Some(Value::Object(_)) => true,
	}
}

use serde_json::Value;
