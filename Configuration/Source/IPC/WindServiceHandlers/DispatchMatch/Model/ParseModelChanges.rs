//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ParseModelChanges: parse one Sky changes array
//!

/// Parses one `changes` array from a Sky model-change payload into the 1-based
/// wire change shape, or `None` when any entry is malformed.
///
/// Malformed entries reject the whole batch so the caller falls back to full
/// text instead of applying a partial edit to the wrong coordinates.
pub(super) fn Fn(Raw:&Value) -> Option<Vec<Value>> {
	let Array = Raw.as_array()?;

	let mut Changes = Vec::with_capacity(Array.len());

	for Entry in Array {
		let Range = Entry.get("range")?;

		let StartLine = Range.get("startLineNumber")?.as_i64()?;

		let StartColumn = Range.get("startColumn")?.as_i64()?;

		let EndLine = Range.get("endLineNumber")?.as_i64()?;

		let EndColumn = Range.get("endColumn")?.as_i64()?;

		// Monaco ranges are 1-based; anything else cannot be translated
		// safely, so let the caller fall back to full text.
		if StartLine < 1 || StartColumn < 1 || EndLine < 1 || EndColumn < 1 {
			return None;
		}

		if StartLine > EndLine
			|| (StartLine == EndLine && StartColumn > EndColumn)
		{
			return None;
		}

		Changes.push(json!({
			"range": {
				"endColumn": EndColumn,
				"endLineNumber": EndLine,
				"startColumn": StartColumn,
				"startLineNumber": StartLine,
			},
			"rangeLength": Entry
				.get("rangeLength")
				.and_then(Value::as_i64)
				.unwrap_or(0),
			"rangeOffset": Entry
				.get("rangeOffset")
				.and_then(Value::as_i64)
				.unwrap_or(0),
			"text": Entry.get("text").and_then(Value::as_str).unwrap_or(""),
		}));
	}

	Some(Changes)
}

use serde_json::{Value, json};
