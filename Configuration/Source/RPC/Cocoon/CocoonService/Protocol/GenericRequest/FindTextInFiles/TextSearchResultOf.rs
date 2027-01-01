//! # FindTextInFiles::TextSearchResultOf: build the raw `IFileMatch` rows for `$handleTextSearchResult`
//!
//! - `Fn(&Matches) -> Vec<Value>`: converts the `FileMatch[]` returned by
//!   `Search::WorkbenchSearch::TextSearch` (`resource` URI string, `matches[]`
//!   with `preview`, 1-based `lineNumber`, 0-based `columns` and optional
//!   `contextBefore`/`contextAfter`) into the vanilla `IFileMatch` rows the
//!   extension host expects: `{ resource: URIComponents, results: [...] }`.
//!   Each matched line becomes an `ITextSearchMatch` whose `rangeLocations`
//!   carry 1-based `source` and preview positions;
//!   `contextBefore`/`contextAfter` lines become `ITextSearchContext` rows with
//!   1-based `lineNumber`.
//! - Skips a file whose resource is not a parseable URL or that produced no
//!   results (mechanism: `continue`).
//!
//! ## Limits
//!
//! - A line with no recorded columns still emits one match row with an empty
//!   `rangeLocations` array; the ext-host consumer receives the preview text
//!   without highlighted ranges, matching the provider's whole-line fallback.
//! - Only `preview` (the matching line) is sent; captures, multi-line ranges,
//!   `webviewIndex` and `cellFragment` have no Mountain counterpart.

/// Converts Mountain `FileMatch[]` JSON into raw `IFileMatch` rows.
pub(super) fn Fn(Matches: &Value) -> Vec<Value> {
	let mut Files: Vec<Value> = Vec::new();

	// Accept the engine-emitted page `{ files, limitHit, messages }` and the
	// legacy bare `FileMatch[]` array.
	let PageFiles = Matches.get("files").and_then(Value::as_array);

	let Some(LineFiles) = PageFiles.or_else(|| Matches.as_array()) else {
		return Files;
	};

	for File in LineFiles {
		let Some(Resource) = File.get("resource").and_then(Value::as_str)
		else {
			continue;
		};

		let Ok(URI) = url::Url::parse(Resource) else {
			continue;
		};

		let mut Results: Vec<Value> = Vec::new();

		if let Some(LineMatches) = File.get("matches").and_then(Value::as_array)
		{
			for LineMatch in LineMatches {
				let Preview = LineMatch
					.get("preview")
					.and_then(Value::as_str)
					.unwrap_or("");

				let LineNumber = LineMatch
					.get("lineNumber")
					.and_then(Value::as_u64)
					.unwrap_or(1)
					.max(1);

				if let Some(Before) =
					LineMatch.get("contextBefore").and_then(Value::as_array)
				{
					let Count = Before.len() as u64;

					let First = LineNumber.saturating_sub(Count).max(1);

					for (Index, Text) in Before.iter().enumerate() {
						Results.push(json!({
							"lineNumber": First + Index as u64,
							"text": Text,
						}));
					}
				}

				let Columns = LineMatch
					.get("columns")
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Ranges: Vec<Value> = Vec::with_capacity(Columns.len());

				for Column in &Columns {
					let Start = Column
						.get("start")
						.and_then(Value::as_u64)
						.unwrap_or(0)
						+ 1;

					let End =
						Column.get("end").and_then(Value::as_u64).unwrap_or(0)
							+ 1;

					let Source = json!({
						"endColumn": End,
						"endLineNumber": LineNumber,
						"startColumn": Start,
						"startLineNumber": LineNumber,
					});

					let PreviewRange = json!({
						"endColumn": End,
						"endLineNumber": 1,
						"startColumn": Start,
						"startLineNumber": 1,
					});

					Ranges.push(json!({
						"preview": PreviewRange,
						"source": Source,
					}));
				}

				Results.push(json!({
					"previewText": Preview,
					"rangeLocations": Ranges,
				}));

				if let Some(After) =
					LineMatch.get("contextAfter").and_then(Value::as_array)
				{
					for (Index, Text) in After.iter().enumerate() {
						Results.push(json!({
							"lineNumber": LineNumber + 1 + Index as u64,
							"text": Text,
						}));
					}
				}
			}
		}

		if Results.is_empty() {
			continue;
		}

		Files.push(json!({
			"resource": URIComponentsOf(&URI),
			"results": Results,
		}));
	}

	Files
}

use serde_json::{Value, json};

use crate::Environment::Workspace::WorkspaceProvider::Registration::URIComponentsOf::Fn as URIComponentsOf;
