//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Locations: maps an extHost location or `LocationLink` DTO array to typed locations

/// Maps an extHost location or `LocationLink` DTO array to typed locations.
pub(crate) fn Fn(Value: &Value) -> Option<Vec<LocationDTO::DTOLocation>> {
	Value
		.as_array()?
		.iter()
		.map(|Location| {
			let Object = Location.as_object()?;

			let URI = Object
				.get("uri")
				.and_then(URLOf)
				.or_else(|| Object.get("targetUri").and_then(URLOf))?;

			let (StartLine, StartColumn, EndLine, EndColumn) = Object
				.get("range")
				.and_then(FlatRange)
				.or_else(|| Object.get("targetRange").and_then(FlatRange))?;

			Some(LocationDTO::DTOLocation {
				Range: RangeDTO::DTORange {
					EndColumn,
					EndLineNumber: EndLine,
					StartColumn,
					StartLineNumber: StartLine,
				},

				URI,
			})
		})
		.collect()
}

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;

use super::{super::RangeWire::FlatRange::Fn as FlatRange, URLOf::Fn as URLOf};
