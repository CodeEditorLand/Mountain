//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire::FlatRange: reads a flat one-based range value as `(startLine, startColumn, endLine, endColumn)`

/// Reads a flat one-based range value as `(startLine, startColumn, endLine,
/// endColumn)`.
pub(crate) fn Fn(Value: &Value) -> Option<(u32, u32, u32, u32)> {
	let Normalized = Range::Fn(Value);

	let Object = Normalized.as_object()?;

	let StartLine = Object.get("startLineNumber")?.as_u64()?;

	let StartColumn = Object.get("startColumn")?.as_u64()?;

	let EndLine = Object.get("endLineNumber")?.as_u64()?;

	let EndColumn = Object.get("endColumn")?.as_u64()?;

	Some((
		u32::try_from(StartLine).ok()?,
		u32::try_from(StartColumn).ok()?,
		u32::try_from(EndLine).ok()?,
		u32::try_from(EndColumn).ok()?,
	))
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
