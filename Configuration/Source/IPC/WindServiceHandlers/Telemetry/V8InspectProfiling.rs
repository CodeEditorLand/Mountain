//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::V8InspectProfiling: V8 inspector profiling channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`:
//!   - `v8InspectProfiling:startProfiling()`: records a process-local start
//!     timestamp (wall-clock epoch milliseconds) and returns `""` (the empty
//!     profile name the workbench expects);
//!   - `v8InspectProfiling:stopProfiling()`: returns a profile object `{ nodes:
//!     [], samples: [], timeDeltas: [], startTime, endTime }` whose `endTime`
//!     is the elapsed milliseconds since `startProfiling` (0 when profiling was
//!     not started);
//!   - unknown `v8InspectProfiling:*` commands return `None`.
//! - `MUST` keep the start timestamp process-local only (mechanism:
//!   `OnceLock<Mutex<Option<u64>>>`).
//!
//! ## Limits
//!
//! - Does not sample V8 CPU; `nodes`/`samples`/`timeDeltas` are always empty
//!   (no V8 inspector is attached in the Tauri webview).
//! - A poisoned mutex returns an error naming the command rather than
//!   panicking.

pub mod Started;

pub mod Route;

#[cfg(test)]
mod Test {
	#[test]
	fn V8InspectProfiling_Starts_And_Stops() {
		assert_eq!(
			Route("v8InspectProfiling:startProfiling", &[])
				.expect("start arm")
				.unwrap(),

			json!("")
		);

		let Profile = Route("v8InspectProfiling:stopProfiling", &[])
			.expect("stop arm")
			.unwrap();

		assert!(Profile["nodes"].as_array().unwrap().is_empty());

		assert!(Profile["samples"].as_array().unwrap().is_empty());

		assert!(Profile["timeDeltas"].as_array().unwrap().is_empty());

		assert!(Profile["endTime"].is_u64());

		assert!(Route("v8InspectProfiling:unknown", &[]).is_none());
	}

	use serde_json::json;

	use super::{Route::Fn as Route, Started::Fn as Started};
}
