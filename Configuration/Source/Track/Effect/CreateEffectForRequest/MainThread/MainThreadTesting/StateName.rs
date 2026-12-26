//! # CreateEffectForRequest::MainThread::Families::MainThreadTesting::StateName: test result state name
//!
//! ## Contract
//!
//! - `Fn(u64) -> &'static str`: maps the numeric `TestResultState` enum to its
//!   camel-case name (`queued`, `running`, `passed`, `failed`, `skipped`,
//!   `errored`, and `unset` for any other value).
//!
//! ## Limits
//!
//! - Reads the numeric state only; no validation or storage.

/// Maps the numeric `TestResultState` enum to its camel-case name.
pub fn Fn(State:u64) -> &'static str {

	match State {
		1 => "queued",

		2 => "running",

		3 => "passed",

		4 => "failed",

		5 => "skipped",

		6 => "errored",

		_ => "unset",
	}
}
