//! # Mountain::IPC::WindServiceHandlers::V8InspectProfiling: V8 inspector profiling channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`:
//!   - `v8InspectProfiling:startProfiling()`: records a process-local start
//!     instant and returns `""` (the empty profile name the workbench expects);
//!   - `v8InspectProfiling:stopProfiling()`: returns a profile object `{ nodes:
//!     [], samples: [], timeDeltas: [], startTime, endTime }` whose `endTime`
//!     is the elapsed milliseconds since `startProfiling` (0 when profiling was
//!     not started);
//!   - unknown `v8InspectProfiling:*` commands return `None`.
//! - `MUST` keep the start instant process-local only (mechanism:
//!   `OnceLock<Mutex<Option<Instant>>>`).
//!
//! ## Limits
//!
//! - Does not sample V8 CPU; `nodes`/`samples`/`timeDeltas` are always empty
//!   (no V8 inspector is attached in the Tauri webview).
//! - A poisoned mutex returns an error naming the command rather than
//!   panicking.

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use serde_json::{Value, json};

/// The process-local profiling start instant.
fn Started() -> &'static Mutex<Option<Instant>> {
	static Store:OnceLock<Mutex<Option<Instant>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(None))
}

/// Dispatches one `v8InspectProfiling:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"v8InspectProfiling:startProfiling" => {
			match Started().lock() {
				Ok(mut Slot) => {
					*Slot = Some(Instant::now());

					Some(Ok(json!("")))
				},

				Err(_) => {
					Some(Err(
						"v8InspectProfiling:startProfiling: store poisoned"
							.to_string(),
					))
				},
			}
		},

		"v8InspectProfiling:stopProfiling" => {
			match Started().lock() {
				Ok(mut Slot) => {
					let Elapsed = Slot
						.take()
						.map(|Start| Start.elapsed().as_millis() as u64)
						.unwrap_or(0);

					Some(Ok(json!({
						"endTime": Elapsed,
						"nodes": [],
						"samples": [],
						"startTime": 0,
						"timeDeltas": [],
					})))
				},

				Err(_) => {
					Some(Err(
						"v8InspectProfiling:stopProfiling: store poisoned"
							.to_string(),
					))
				},
			}
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use super::*;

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
}
