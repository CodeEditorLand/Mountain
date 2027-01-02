//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Range: normalises a range value to the flat one-based extHost wire shape

/// Normalises a range value to the flat one-based extHost wire shape.
pub(crate) fn Fn(Value: &Value) -> Value {
	let Some(Object) = Value.as_object() else {
		return Value.clone();
	};

	if Object.contains_key("startLineNumber")
		&& Object.contains_key("startColumn")
		&& Object.contains_key("endLineNumber")
		&& Object.contains_key("endColumn")
	{
		return Value.clone();
	}

	if Object.contains_key("selectionStartLineNumber")
		&& Object.contains_key("selectionStartColumn")
		&& Object.contains_key("positionLineNumber")
		&& Object.contains_key("positionColumn")
	{
		return Value.clone();
	}

	// Legacy proto-shaped ranges use PascalCase zero-based keys.
	if let (
		Some(StartLine),
		Some(StartColumn),
		Some(EndLine),
		Some(EndColumn),
	) = (
		Object.get("StartLineNumber").and_then(Value::as_u64),
		Object.get("StartColumn").and_then(Value::as_u64),
		Object.get("EndLineNumber").and_then(Value::as_u64),
		Object.get("EndColumn").and_then(Value::as_u64),
	) {
		return json!({
			"endColumn":EndColumn.saturating_add(1),
			"endLineNumber":EndLine.saturating_add(1),
			"startColumn":StartColumn.saturating_add(1),
			"startLineNumber":StartLine.saturating_add(1),
		});
	}

	let End = Object.get("end").or_else(|| Object.get("_end"));

	if let (Some(Start), Some(End)) =
		(Object.get("start").or_else(|| Object.get("_start")), End)
	{
		if let (Some((StartLine, StartColumn)), Some((EndLine, EndColumn))) =
			(Endpoint::Fn(Start), Endpoint::Fn(End))
		{
			return json!({
				"endColumn":EndColumn,
				"endLineNumber":EndLine,
				"startColumn":StartColumn,
				"startLineNumber":StartLine,
			});
		}
	}

	Value.clone()
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;

use super::Endpoint;
