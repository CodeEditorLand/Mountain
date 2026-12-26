//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::ValueToComparableString: comparison string coercion

/// Coerce a context value to its string form for `==`/`!=` comparisons
/// (VS Code compares loosely against the literal's source text).
pub(super) fn Fn(ContextValue:&Value) -> String {

	match ContextValue {
		Value::String(Text) => Text.clone(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Number(Number) => Number.to_string(),

		Value::Null => "undefined".to_string(),

		Other => Other.to_string(),
	}
}

use serde_json::Value;
