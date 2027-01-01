//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Evaluate::ValueToComparableString: comparison string coercion

/// Coerce a context value to its string form the way JavaScript's
/// `String(value)` does: `null` -> `"null"`, booleans and numbers use their
/// JavaScript spelling, arrays join their elements with `,` (a `null` element
/// becomes empty) and any object becomes `"[object Object]"`.
pub(super) fn Fn(ContextValue: &Value) -> String {
	match ContextValue {
		Value::Null => "null".to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Number(Number) => super::JsNumber::NumberToString(Number),

		Value::String(Text) => Text.clone(),

		Value::Array(Items) => {
			Items
				.iter()
				.map(|Item| {
					match Item {
						Value::Null => String::new(),

						Other => self::Fn(Other),
					}
				})
				.collect::<Vec<String>>()
				.join(",")
		},

		Value::Object(_) => "[object Object]".to_string(),
	}
}

use serde_json::Value;
