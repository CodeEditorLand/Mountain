//! # CreateEffectForRequest::MainThread::Families::MainThreadNotebooks::Serializer::PatternMatches: filename-pattern matcher

use serde_json::Value;

/// Matches one notebook `filenamePattern` against a URI/path.
pub(in super::super) fn Fn(Pattern:&Value, Candidate:&str) -> bool {
	match Pattern {
		Value::String(Text) => {
			match globset::Glob::new(Text) {
				Ok(Glob) => Glob.compile_matcher().is_match(Candidate),

				Err(_) => false,
			}
		},

		Value::Object(Object) => {
			let Include = Object
				.get("include")
				.map(|Each| Fn(Each, Candidate))
				.unwrap_or(false);

			let Exclude = Object
				.get("exclude")
				.map(|Each| Fn(Each, Candidate))
				.unwrap_or(false);

			Include && !Exclude
		},

		_ => false,
	}
}
