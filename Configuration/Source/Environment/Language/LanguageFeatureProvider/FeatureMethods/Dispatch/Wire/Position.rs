//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Position: serialises one zero-based position as the one-based extHost wire position

/// Serialises one zero-based position as the one-based extHost wire position.
pub(crate) fn Fn(Position: &PositionDTO::DTOPosition) -> Value {
	Common::Generated::ValueConverters::Position_ToWire(Position)
}

use Common::LanguageFeature::DTO::Position as PositionDTO;
use serde_json::Value;
