//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::PatternMatches: filename-pattern matcher

/// Matches one notebook `filenamePattern` against a URI/path.
pub(in super::super) fn Fn(Pattern: &Value, Candidate: &str) -> bool {
	match Pattern {
		Value::String(Text) => {
			match globset::Glob::new(Text) {
				Ok(Glob) => Glob.compile_matcher().is_match(Candidate),

				Err(_) => false,
			}
		},

		Value::Object(Object) => {
			Object
				.get("include")
				.map(|Each| Fn(Each, Candidate))
				.unwrap_or(false)
				&& !Object
					.get("exclude")
					.map(|Each| Fn(Each, Candidate))
					.unwrap_or(false)
		},

		_ => false,
	}
}

use serde_json::Value;
