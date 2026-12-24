//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Search::FindInFiles::NormalizeGlobArgument: normalize include/exclude globs
//!

use serde_json::Value;

/// Normalizes a positional include/exclude argument that arrives as either a
/// single glob string or a `string[]` into a JSON array of non-empty glob
/// strings. Returns `None` when nothing usable remains.
pub(super) fn Fn(Argument:Option<&Value>) -> Option<Vec<Value>> {
	match Argument {
		Some(Value::String(Pattern)) if !Pattern.is_empty() => {
			Some(vec![Value::String(Pattern.clone())])
		},

		Some(Value::Array(Items)) => {
			let Patterns:Vec<Value> = Items
				.iter()
				.filter(|Item| {
					Item.as_str()
						.map(|Pattern| !Pattern.is_empty())
						.unwrap_or(false)
				})
				.cloned()
				.collect();

			if Patterns.is_empty() { None } else { Some(Patterns) }
		},

		_ => None,
	}
}
