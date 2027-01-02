//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Endpoint: reads one endpoint object as one-based `(line, column)` wire values

/// Reads one endpoint object as one-based `(line, column)` wire values.
pub(crate) fn Fn(Value: &Value) -> Option<(u64, u64)> {
	let Object = Value.as_object()?;

	if let (Some(Line), Some(Column)) = (
		Object.get("lineNumber").and_then(Value::as_u64),
		Object.get("column").and_then(Value::as_u64),
	) {
		return Some((Line, Column));
	}

	if let (Some(Line), Some(Character)) = (
		Object.get("line").and_then(Value::as_u64),
		Object.get("character").and_then(Value::as_u64),
	) {
		return Some((Line.saturating_add(1), Character.saturating_add(1)));
	}

	if let (Some(Line), Some(Character)) = (
		Object.get("_line").and_then(Value::as_u64),
		Object.get("_character").and_then(Value::as_u64),
	) {
		return Some((Line.saturating_add(1), Character.saturating_add(1)));
	}

	if let (Some(Line), Some(Character)) = (
		Object.get("Line").and_then(Value::as_u64),
		Object.get("Character").and_then(Value::as_u64),
	) {
		return Some((Line.saturating_add(1), Character.saturating_add(1)));
	}

	None
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;
