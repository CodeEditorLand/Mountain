//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::Wire: extHost wire conversions
//!
//! ## Contract
//!
//! - `Position(<Position>) -> Value`: serialises a zero-based
//!   `Position::DTOPosition` as the one-based extHost `IPosition` wire shape `{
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
//! - `TextEdits(<Value>) -> Option<Vec<TextEdit::DTOTextEdit>>`: maps an extHost
//!   `TextEdit` DTO array (`{ range, text }` or `{ range, newText }`) to the
//!   typed DTO with a flat one-based range.
//! - `Locations(<Value>) -> Option<Vec<Location::DTOLocation>>`: maps an extHost
//!   location or `LocationLink` DTO array (`uri`/`targetUri` plus
//!   `range`/`targetRange`) to the typed DTO with a parsed `URL` and flat
//!   one-based range.
//! - Refuses nothing: every conversion returns a value; an unrecognised shape
//!   is forwarded unchanged so the caller's failure stays visible.
//!
//! ## Limits
//!
//! - Does not infer whether `{ start: { lineNumber, column } }` was produced by
//!   a zero-based `Position::DTOPosition` serialiser: `lineNumber`/`column` endpoint
//!   keys are treated as one-based (the VSCode wire shape).
//! - Does not rewrite range shapes nested anywhere except `stoppedLocation` and
//!   `selectedSuggestionInfo.range`.
//! - Does not validate line/column ordering or bounds.
//!
//! ## Categories
//!
//! - `RangeWire` groups range and endpoint normalisation: `Range`, `Endpoint`,
//!   `FlatRange`, `ColorInfo`, `Context`, `Ranges` and `TextEdits`.
//! - `PositionWire` groups position serialisation and DTO mapping: `Position`,
//!   `Positions`, `URLOf` and `Locations`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Wire::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "Wire/RangeWire.rs"]
pub mod RangeWire;

#[path = "Wire/PositionWire.rs"]
pub mod PositionWire;

pub use RangeWire::*;

pub use PositionWire::*;
