//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::TestResults: test result channel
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

pub mod Results;

pub mod Route;

#[cfg(test)]
mod Test {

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

	use serde_json::json;

	use super::{
	Results::Fn as Results,
	Route::Fn as Route,
};
}
