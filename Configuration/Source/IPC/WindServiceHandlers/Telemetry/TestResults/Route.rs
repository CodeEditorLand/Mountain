//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::TestResults::Route::Fn: dispatches one `test:*` command, or `None` when unknown

/// Dispatches one `test:*` command, or `None` when unknown.
pub fn Fn(Command: &str, Arguments: &[Value]) -> Option<Result<Value, String>> {
	match Command {
		"test:addResult" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			match super::Results::Fn().lock() {
				Ok(mut Rows) => {
					Rows.push(Payload);

					Some(Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Test:ResultAdded",
						),
					))
				},

				Err(_) => {
					Some(Err(
						"test:addResult: result store poisoned".to_string()
					))
				},
			}
		},

		"test:getResults" => {
			match super::Results::Fn().lock() {
				Ok(Rows) => Some(Ok(Value::Array(Rows.clone()))),

				Err(_) => {
					Some(Err(
						"test:getResults: result store poisoned".to_string()
					))
				},
			}
		},

		"test:clearResults" => {
			if let Ok(mut Rows) = super::Results::Fn().lock() {
				Rows.clear();
			}

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Test:ResultsCleared",
				),
			))
		},

		_ => None,
	}
}

use std::sync::{Mutex, OnceLock};

use serde_json::Value;
