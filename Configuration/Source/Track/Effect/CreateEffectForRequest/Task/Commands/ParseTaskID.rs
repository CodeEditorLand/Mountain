//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Commands::ParseTaskID: task id parser
//!
//! ## Contract
//!
//! - `Fn(&str) -> Option<u64>`: parses a numeric or `task-<n>` task id.
//!
//! ## Limits
//!
//! - Returns `None` for any other spelling; does not validate the id.

/// Parses a numeric or `task-<n>` task id.
pub fn Fn(Text:&str) -> Option<u64> {

	Text.parse::<u64>().ok().or_else(|| {
		Text.strip_prefix("task-").and_then(|Rest| Rest.parse::<u64>().ok())
	})
}
