//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Context: normalises the range fields carried by a provider context object

/// Normalises the range fields carried by a provider context object.
pub(crate) fn Fn(Value: &Value) -> Value {
	let Some(Object) = Value.as_object() else {
		return Value.clone();
	};

	let mut Output: Map<String, Value> = Object.clone();

	if let Some(Stopped) = Output.get("stoppedLocation").cloned() {
		Output.insert("stoppedLocation".to_string(), Range::Fn(&Stopped));
	}

	if let Some(Selected) = Output.get("selectedSuggestionInfo").cloned() {
		if let Some(SelectedObject) = Selected.as_object() {
			let mut SelectedClone = SelectedObject.clone();

			if let Some(SelectedRange) = SelectedClone.get("range").cloned() {
				SelectedClone
					.insert("range".to_string(), Range::Fn(&SelectedRange));
			}

			Output.insert(
				"selectedSuggestionInfo".to_string(),
				Value::Object(SelectedClone),
			);
		}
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
