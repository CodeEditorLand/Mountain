//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::ColorInfo: normalises the `range` field carried by a color-information object

/// Normalises the `range` field carried by a color-information object.
pub(crate) fn Fn(Value: &Value) -> Value {
	let Some(Object) = Value.as_object() else {
		return Value.clone();
	};

	let mut Output = Object.clone();

	if let Some(RangeValue) = Output.get("range").cloned() {
		Output.insert("range".to_string(), Range::Fn(&RangeValue));
	}

	Value::Object(Output)
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;

use super::Range;
