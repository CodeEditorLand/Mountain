//! # LibraryMountain::IPC::WindServiceHandlers::TestResults: test result channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   `test` channel:
//!   - `test:addResult(result)`: appends the argument verbatim to the
//!     process-local results list and acks `Test:ResultAdded`;
//!   - `test:getResults()`: returns the stored results as a JSON array (`[]`
//!     when empty);
//!   - `test:clearResults()`: empties the list and acks `Test:ResultsCleared`;
//!   - unknown `test:*` commands return `None`.
//! - `MUST` keep results process-local only (mechanism:
//!   `OnceLock<Mutex<Vec<Value>>>`); nothing is persisted or written to disk.
//!
//! ## Limits
//!
//! - Does not order, dedupe or validate results; each `addResult` appends
//!   whatever JSON value it is given.
//! - Not shared across processes or windows.
//! - A poisoned mutex returns an error naming the command rather than
//!   panicking.

use std::sync::{Mutex, OnceLock};

use serde_json::Value;

/// The process-local test results list.
fn Results() -> &'static Mutex<Vec<Value>> {

	static Store:OnceLock<Mutex<Vec<Value>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(Vec::new()))
}

/// Dispatches one `test:*` command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match Command {
		"test:addResult" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			match Results().lock() {
				Ok(mut Rows) => {
					Rows.push(Payload);

					Some(Store::Discard::Ack(Store::Discard::Reason::New(
						"Test:ResultAdded",
					)))
				},

				Err(_) => {
					Some(Err(
						"test:addResult: result store poisoned".to_string()
					))
				},
			}
		},

		"test:getResults" => {
			match Results().lock() {
				Ok(Rows) => Some(Ok(Value::Array(Rows.clone()))),

				Err(_) => {
					Some(Err(
						"test:getResults: result store poisoned".to_string()
					))
				},
			}
		},

		"test:clearResults" => {
			if let Ok(mut Rows) = Results().lock() {
				Rows.clear();
			}

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Test:ResultsCleared",
			)))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	#[test]
	fn TestResults_Adds_Gets_And_Clears() {
		assert!(Route("test:clearResults", &[]).expect("clear arm").is_ok());

		assert!(
			Route("test:getResults", &[])
				.expect("get arm")
				.unwrap()
				.as_array()
				.unwrap()
				.is_empty()
		);

		assert!(
			Route(
				"test:addResult",

				&[json!({ "id": "run-1", "passed": true })]
			)
			.expect("add arm")
			.is_ok()
		);

		let Rows = Route("test:getResults", &[]).expect("get arm").unwrap();

		assert_eq!(Rows.as_array().unwrap().len(), 1);

		assert_eq!(Rows[0]["id"], "run-1");

		assert!(Route("test:clearResults", &[]).expect("clear arm").is_ok());

		assert!(
			Route("test:getResults", &[])
				.expect("get arm")
				.unwrap()
				.as_array()
				.unwrap()
				.is_empty()
		);

		assert!(Route("test:unknown", &[]).is_none());
	}
}
