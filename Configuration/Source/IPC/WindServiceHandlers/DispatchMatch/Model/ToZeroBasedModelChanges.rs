//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::ToZeroBasedModelChanges: convert 1-based changes to 0-based

/// Converts 1-based Monaco changes into the 0-based shape
/// `DocumentStateDTO::ApplyChanges` expects.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) fn Fn(
	Changes: &[Value],
) -> Value {
	Value::Array(
		Changes
			.iter()
			.filter_map(|Change| {
				let Range = Change.get("range")?;

				let StartLine =
					Range.get("startLineNumber")?.as_i64()?.saturating_sub(1);

				let StartColumn =
					Range.get("startColumn")?.as_i64()?.saturating_sub(1);

				let EndLine =
					Range.get("endLineNumber")?.as_i64()?.saturating_sub(1);

				Some(json!({
					"range": {
						"endColumn": Range.get("endColumn")?.as_i64()?.saturating_sub(1),
						"endLineNumber": EndLine,
						"startColumn": StartColumn,
						"startLineNumber": StartLine,
					},
					"text": Change
						.get("text")
						.and_then(Value::as_str)
						.unwrap_or(""),
				}))
			})
			.collect(),
	)
}

use serde_json::{Value, json};
