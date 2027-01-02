//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::TextEdits: maps an extHost `TextEdit` DTO array to typed edits

/// Maps an extHost `TextEdit` DTO array to typed edits.
pub(crate) fn Fn(Value: &Value) -> Option<Vec<TextEditDTO::DTOTextEdit>> {
	Value
		.as_array()?
		.iter()
		.map(|Edit| {
			let Object = Edit.as_object()?;

			let (StartLine, StartColumn, EndLine, EndColumn) =
				FlatRange::Fn(Object.get("range")?)?;

			Some(TextEditDTO::DTOTextEdit {
				NewText: Object
					.get("newText")
					.or_else(|| Object.get("text"))?
					.as_str()?
					.to_string(),

				Range: RangeDTO::DTORange {
					EndColumn,
					EndLineNumber: EndLine,
					StartColumn,
					StartLineNumber: StartLine,
				},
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

use super::FlatRange;
