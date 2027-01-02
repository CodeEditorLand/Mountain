//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Ranges: normalises each range in an array through `Range`

/// Normalises each range in an array through `Range`.
pub(crate) fn Fn(Value: &Value) -> Value {
	match Value.as_array() {
		Some(Items) => Value::Array(Items.iter().map(Range).collect()),

		None => Value.clone(),
	}
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;

use super::Range::Fn as Range;
