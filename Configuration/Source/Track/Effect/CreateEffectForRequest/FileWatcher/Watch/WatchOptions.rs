//! # CreateEffectForRequest::FileWatcher::Watch::WatchOptions: watch options parser

/// Parses the options for `FileWatcher.Watch` into `(recursive, pattern)`.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Files::FileWatcher) fn Fn(
	Parameters: &Value,
) -> (bool, Option<String>) {
	match Parameters.get(1) {
		Some(Value::Bool(Flag)) => (*Flag, None),

		Some(Value::String(Pattern)) => {
			let Pattern = Pattern.trim();

			if Pattern.is_empty() {
				(true, None)
			} else {
				(true, Some(Pattern.to_string()))
			}
		},

		Some(Value::Object(Map)) => {
			let Recursive =
				Map.get("recursive").and_then(Value::as_bool).unwrap_or(true);

			let Pattern = Map
				.get("pattern")
				.and_then(Value::as_str)
				.map(str::trim)
				.filter(|P| !P.is_empty())
				.map(str::to_string);

			let Pattern = Pattern.or_else(|| {
				// The provider compiles `{a,b}` into an alternation, so
				// `excludes` is folded into that form rather than joined
				// with `|` (which the compiler escapes as a literal).
				let Globs: Vec<&str> = Map
					.get("excludes")
					.and_then(Value::as_array)
					.map(|Array| {
						Array.iter().filter_map(Value::as_str).collect()
					})
					.unwrap_or_default();

				if Globs.is_empty() {
					None
				} else {
					Some(format!("{{{}}}", Globs.join(",")))
				}
			});

			(Recursive, Pattern)
		},

		_ => (true, None),
	}
}

use serde_json::Value;
