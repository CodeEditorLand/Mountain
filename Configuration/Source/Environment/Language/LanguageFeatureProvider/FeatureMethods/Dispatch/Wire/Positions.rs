//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Positions: serialises a list of zero-based positions as one-based wire positions

/// Serialises a list of zero-based positions as one-based wire positions.
pub(crate) fn Fn(Positions: &[PositionDTO::DTOPosition]) -> Value {
	Value::Array(Positions.iter().map(Position).collect())
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;

use super::Position::Fn as Position;
