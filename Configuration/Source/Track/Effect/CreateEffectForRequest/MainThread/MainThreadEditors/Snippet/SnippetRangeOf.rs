//! # CreateEffectForRequest::MainThread::Families::MainThreadEditors::Snippet::SnippetRangeOf: snippet range reader

/// Reads one 1-based range from a snippet range or a stored selection.
pub fn Fn(Range:&Value) -> Option<Value> {

	let StartLine =
		super::SnippetPositionOf::Fn(Range, "startLineNumber", "/start/line")
			.or_else(|| {
				super::SnippetPositionOf::Fn(
					Range,

					"startLineNumber",

					"/start/_line",
				)
			});

	let StartColumn =
		super::SnippetPositionOf::Fn(Range, "startColumn", "/start/character")
			.or_else(|| {
				super::SnippetPositionOf::Fn(
					Range,

					"startColumn",

					"/start/_character",
				)
			});

	let EndLine =
		super::SnippetPositionOf::Fn(Range, "endLineNumber", "/end/line")
			.or_else(|| {
				super::SnippetPositionOf::Fn(
					Range,

					"endLineNumber",

					"/end/_line",
				)
			});

	match (
		StartLine,

		StartColumn,

		EndLine,

		super::SnippetPositionOf::Fn(Range, "endColumn", "/end/character")
			.or_else(|| {
				super::SnippetPositionOf::Fn(
					Range,

					"endColumn",

					"/end/_character",
				)
			}),
	) {
		(Some(SL), Some(SC), Some(EL), Some(EC)) => {
			Some(json!({
				"endColumn": EC.max(1),
				"endLineNumber": EL.max(1),
				"startColumn": SC.max(1),
				"startLineNumber": SL.max(1),
			}))
		},

		_ => None,
	}
}

use serde_json::{Value, json};
