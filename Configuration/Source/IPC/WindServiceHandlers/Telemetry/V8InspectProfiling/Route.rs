//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::V8InspectProfiling::Route::Fn: dispatches one `v8InspectProfiling:*` command, or `None` when unknown

/// Dispatches one `v8InspectProfiling:*` command, or `None` when unknown.
pub fn Fn(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"v8InspectProfiling:startProfiling" => {
			match super::Started::Fn().lock() {
				Ok(mut Slot) => {
					*Slot = Some(Hosted::Time::Now_Millis::Fn());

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
			match super::Started::Fn().lock() {
				Ok(mut Slot) => {
					Some(Ok(json!({
						"endTime": Slot
						.take()
						.map(|Start| {
							Hosted::Time::Now_Millis::Fn().saturating_sub(Start)
						})
						.unwrap_or(0),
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

use std::sync::{Mutex, OnceLock};

use serde_json::{Value, json};
