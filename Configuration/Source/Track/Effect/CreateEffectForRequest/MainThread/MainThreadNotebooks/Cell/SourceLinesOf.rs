//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Cell::SourceLinesOf: cell source line splitter

use serde_json::Value;

/// Splits a cell source (string or line array) into the ext-host `source`
/// line array.
pub(in super::super) fn Fn(Source:&Value) -> Vec<String> {
	match Source {
		Value::Array(Items) => {
			Items
				.iter()
				.map(|Each| Each.as_str().unwrap_or("").to_string())
				.collect()
		},

		Value::String(Text) => Text.split('\n').map(str::to_string).collect(),

		_ => Vec::new(),
	}
}
