//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods::Wire: extHost wire conversions
//!
//! ## Contract
//!
//! - `Position(<Position>) -> Value`: serialises a zero-based
//!   `Position::Struct` as the one-based extHost `IPosition` wire shape `{
//!   "lineNumber", "column" }` (`lineNumber = LineNumber + 1`, `column = Column
//!   + 1`, saturating at `u64::MAX`).
//! - `Positions(<Positions>) -> Value`: serialises each position with
//!   `Position` into a JSON array.
//! - `Range(<Value>) -> Value`: normalises a range value to the flat one-based
//!   extHost `IRange` wire shape `{ startLineNumber, startColumn,
//!   endLineNumber, endColumn }`; an already flat range, a selection shape
//!   (`selectionStartLineNumber`, `selectionStartColumn`, `positionLineNumber`,
//!   `positionColumn`) and an unrecognised value pass through unchanged.
//!   Endpoint objects under `start`/`end` (or `_start`/`_end`) are accepted:
//!   zero-based `line`/`character`, `_line`/`_character` and `Line`/`Character`
//!   are incremented, one-based `lineNumber`/`column` are kept. Legacy
//!   proto-shaped PascalCase
//!   `StartLineNumber`/`StartColumn`/`EndLineNumber`/`EndColumn` keys are
//!   zero-based and are incremented into the flat shape.
//! - `Context(<Value>) -> Value`: clones a context object and normalises its
//!   `stoppedLocation` and `selectedSuggestionInfo.range` range fields with
//!   `Range`; non-object values pass through unchanged.
//! - `Ranges(<Value>) -> Value`: normalises each element of an array through
//!   `Range` into a JSON array; a non-array value passes through unchanged.
//! - `ColorInfo(<Value>) -> Value`: clones a color-information object and
//!   normalises its `range` field with `Range`; non-object values pass through
//!   unchanged.
//! - `TextEdits(<Value>) -> Option<Vec<TextEdit::Struct>>`: maps an extHost
//!   `TextEdit` DTO array (`{ range, text }` or `{ range, newText }`) to the
//!   typed DTO with a flat one-based range.
//! - `Locations(<Value>) -> Option<Vec<Location::Struct>>`: maps an extHost
//!   location or `LocationLink` DTO array (`uri`/`targetUri` plus
//!   `range`/`targetRange`) to the typed DTO with a parsed `Url` and flat
//!   one-based range.
//! - Refuses nothing: every conversion returns a value; an unrecognised shape
//!   is forwarded unchanged so the caller's failure stays visible.
//!
//! ## Limits
//!
//! - Does not infer whether `{ start: { lineNumber, column } }` was produced by
//!   a zero-based `Position::Struct` serialiser: `lineNumber`/`column` endpoint
//!   keys are treated as one-based (the VSCode wire shape).
//! - Does not rewrite range shapes nested anywhere except `stoppedLocation` and
//!   `selectedSuggestionInfo.range`.
//! - Does not validate line/column ordering or bounds.

use Common::LanguageFeature::DTO::{
	Location as LocationDTO,
	Position as PositionDTO,
	Range as RangeDTO,
	TextEdit as TextEditDTO,
};
use serde_json::{Map, Value, json};
use url::Url;

/// Serialises one zero-based position as the one-based extHost wire position.
pub(crate) fn Position(Position:&PositionDTO::Struct) -> Value {
	json!({
		"column":u64::from(Position.Column).saturating_add(1),
		"lineNumber":u64::from(Position.LineNumber).saturating_add(1),
	})
}

/// Serialises a list of zero-based positions as one-based wire positions.
pub(crate) fn Positions(Positions:&[PositionDTO::Struct]) -> Value {
	Value::Array(Positions.iter().map(Position).collect())
}

/// Reads one endpoint object as one-based `(line, column)` wire values.
fn Endpoint(Value:&Value) -> Option<(u64, u64)> {
	let Object = Value.as_object()?;

	if let (Some(Line), Some(Column)) = (
		Object.get("lineNumber").and_then(Value::as_u64),
		Object.get("column").and_then(Value::as_u64),
	) {
		return Some((Line, Column));
	}

	if let (Some(Line), Some(Character)) = (
		Object.get("line").and_then(Value::as_u64),
		Object.get("character").and_then(Value::as_u64),
	) {
		return Some((Line.saturating_add(1), Character.saturating_add(1)));
	}

	if let (Some(Line), Some(Character)) = (
		Object.get("_line").and_then(Value::as_u64),
		Object.get("_character").and_then(Value::as_u64),
	) {
		return Some((Line.saturating_add(1), Character.saturating_add(1)));
	}

	if let (Some(Line), Some(Character)) = (
		Object.get("Line").and_then(Value::as_u64),
		Object.get("Character").and_then(Value::as_u64),
	) {
		return Some((Line.saturating_add(1), Character.saturating_add(1)));
	}

	None
}

/// Normalises a range value to the flat one-based extHost wire shape.
pub(crate) fn Range(Value:&Value) -> Value {
	let Some(Object) = Value.as_object() else {
		return Value.clone();
	};

	if Object.contains_key("startLineNumber")
		&& Object.contains_key("startColumn")
		&& Object.contains_key("endLineNumber")
		&& Object.contains_key("endColumn")
	{
		return Value.clone();
	}

	if Object.contains_key("selectionStartLineNumber")
		&& Object.contains_key("selectionStartColumn")
		&& Object.contains_key("positionLineNumber")
		&& Object.contains_key("positionColumn")
	{
		return Value.clone();
	}

	// Legacy proto-shaped ranges use PascalCase zero-based keys.
	if let (
		Some(StartLine),
		Some(StartColumn),
		Some(EndLine),
		Some(EndColumn),
	) = (
		Object.get("StartLineNumber").and_then(Value::as_u64),
		Object.get("StartColumn").and_then(Value::as_u64),
		Object.get("EndLineNumber").and_then(Value::as_u64),
		Object.get("EndColumn").and_then(Value::as_u64),
	) {
		return json!({
			"endColumn":EndColumn.saturating_add(1),
			"endLineNumber":EndLine.saturating_add(1),
			"startColumn":StartColumn.saturating_add(1),
			"startLineNumber":StartLine.saturating_add(1),
		});
	}

	let Start = Object.get("start").or_else(|| Object.get("_start"));

	let End = Object.get("end").or_else(|| Object.get("_end"));

	if let (Some(Start), Some(End)) = (Start, End) {
		if let (Some((StartLine, StartColumn)), Some((EndLine, EndColumn))) =
			(Endpoint(Start), Endpoint(End))
		{
			return json!({
				"endColumn":EndColumn,
				"endLineNumber":EndLine,
				"startColumn":StartColumn,
				"startLineNumber":StartLine,
			});
		}
	}

	Value.clone()
}

/// Normalises the range fields carried by a provider context object.
pub(crate) fn Context(Value:&Value) -> Value {
	let Some(Object) = Value.as_object() else {
		return Value.clone();
	};

	let mut Output:Map<String, Value> = Object.clone();

	if let Some(Stopped) = Output.get("stoppedLocation").cloned() {
		Output.insert("stoppedLocation".to_string(), Range(&Stopped));
	}

	if let Some(Selected) = Output.get("selectedSuggestionInfo").cloned() {
		if let Some(SelectedObject) = Selected.as_object() {
			let mut SelectedClone = SelectedObject.clone();

			if let Some(SelectedRange) = SelectedClone.get("range").cloned() {
				SelectedClone
					.insert("range".to_string(), Range(&SelectedRange));
			}

			Output.insert(
				"selectedSuggestionInfo".to_string(),
				Value::Object(SelectedClone),
			);
		}
	}

	Value::Object(Output)
}

/// Normalises each range in an array through `Range`.
pub(crate) fn Ranges(Value:&Value) -> Value {
	match Value.as_array() {
		Some(Items) => Value::Array(Items.iter().map(Range).collect()),

		None => Value.clone(),
	}
}

/// Normalises the `range` field carried by a color-information object.
pub(crate) fn ColorInfo(Value:&Value) -> Value {
	let Some(Object) = Value.as_object() else {
		return Value.clone();
	};

	let mut Output = Object.clone();

	if let Some(RangeValue) = Output.get("range").cloned() {
		Output.insert("range".to_string(), Range(&RangeValue));
	}

	Value::Object(Output)
}

/// Reads a flat one-based range value as `(startLine, startColumn, endLine,
/// endColumn)`.
fn FlatRange(Value:&Value) -> Option<(u32, u32, u32, u32)> {
	let Normalized = Range(Value);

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

/// Reads a URI string or `UriComponents` object into a URL.
fn UrlOf(Value:&Value) -> Option<Url> {
	let Text = match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)
			{
				Value_.to_string()
			} else {
				let Scheme = Object
					.get("scheme")
					.and_then(Value::as_str)
					.unwrap_or("file");

				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!("{}://{}{}", Scheme, Authority, Path);

				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}

				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}

				Text
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

/// Maps an extHost `TextEdit` DTO array to typed edits.
pub(crate) fn TextEdits(Value:&Value) -> Option<Vec<TextEditDTO::Struct>> {
	Value
		.as_array()?
		.iter()
		.map(|Edit| {
			let Object = Edit.as_object()?;

			let (StartLine, StartColumn, EndLine, EndColumn) =
				FlatRange(Object.get("range")?)?;

			let NewText = Object
				.get("newText")
				.or_else(|| Object.get("text"))?
				.as_str()?
				.to_string();

			Some(TextEditDTO::Struct {
				NewText,

				Range:RangeDTO::Struct {
					EndColumn,
					EndLineNumber:EndLine,
					StartColumn,
					StartLineNumber:StartLine,
				},
			})
		})
		.collect()
}

/// Maps an extHost location or `LocationLink` DTO array to typed locations.
pub(crate) fn Locations(Value:&Value) -> Option<Vec<LocationDTO::Struct>> {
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
