//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Position: fn

/// Serialises one zero-based position as the one-based extHost wire position.
pub(crate) fn Fn(Position:&PositionDTO::Struct) -> Value {

	json!({
		"column":u64::from(Position.Column).saturating_add(1),
		"lineNumber":u64::from(Position.LineNumber).saturating_add(1),
	})
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};

use serde_json::{Map, Value, json};

use url::Url;
