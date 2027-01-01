//! # LibraryMountain::IPC::WindServiceHandlers::Process::UtilityProcessWorker: utility process worker channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `utilityProcessWorker:*`:
//!   - `utilityProcessWorker:createWorker(options)`: `{ reason: { code: 0 } }`
//!     (the host accepts the request with no worker process to hand back);
//!   - `utilityProcessWorker:disposeWorker(id)`: acks
//!     `UtilityProcessWorker:Disposed`;
//!   - unknown `utilityProcessWorker:*` commands return `None`.
//! - `MUST` keep the acknowledgement shape the workbench expects.
//!
//! ## Limits
//!
//! - Does not spawn a child utility process; there is no worker registry.
//! - Arguments are ignored.

/// Dispatches one `utilityProcessWorker:*` command, or `None` when unknown.
pub fn Route(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"utilityProcessWorker:createWorker" => {
			Some(Ok(json!({ "reason": { "code": 0 } })))
		},

		"utilityProcessWorker:disposeWorker" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"UtilityProcessWorker:Disposed",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn UtilityProcessWorker_Acks() {
		assert_eq!(
			Route("utilityProcessWorker:createWorker", &[])
				.expect("create arm")
				.unwrap(),
			json!({ "reason": { "code": 0 } })
		);

		assert!(
			Route("utilityProcessWorker:disposeWorker", &[json!("w")])
				.expect("dispose arm")
				.is_ok()
		);

		assert!(Route("utilityProcessWorker:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
