//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::Locations: fn

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;
use super::UrlOf::Fn as UrlOf;
use super::super::RangeWire::FlatRange::Fn as FlatRange;

/// Maps an extHost location or `LocationLink` DTO array to typed locations.
pub(crate) fn Fn(Value:&Value) -> Option<Vec<LocationDTO::Struct>> {
	Value
		.as_array()?
		.iter()
		.map(|Location| {
			let Object = Location.as_object()?;

			let URI = Object
				.get("uri")
				.and_then(UrlOf)
				.or_else(|| Object.get("targetUri").and_then(UrlOf))?;

			let RangeValue = Object
				.get("range")
				.and_then(FlatRange)
				.or_else(|| Object.get("targetRange").and_then(FlatRange))?;

			let (StartLine, StartColumn, EndLine, EndColumn) = RangeValue;

			Some(LocationDTO::Struct {
				Range:RangeDTO::Struct {
					EndColumn,
					EndLineNumber:EndLine,
					StartColumn,
					StartLineNumber:StartLine,
				},

				URI,
			})
		})
		.collect()
}
