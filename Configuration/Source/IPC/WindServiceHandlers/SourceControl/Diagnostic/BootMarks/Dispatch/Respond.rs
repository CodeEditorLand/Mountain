//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic::BootMarks::Dispatch::Respond: respond with boot marks

/// Resolves the parked request named by `Arguments[0]` with `Arguments[1]`.
///
/// Answers `Value::Null` when the request id is missing or unknown.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let RequestID = match Arguments.first().and_then(Value::as_str) {
		Some(ID) => ID.to_string(),

		None => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Diagnostic:BootMarks",
				),
			);
		},
	};

	match match super::super::State::Table::Fn().lock() {
		Ok(mut Guard) => Guard.remove(&RequestID),

		Err(_) => None,
	} {
		Some(Sender) => {
			let _ = Sender.send(
				Arguments.get(1).cloned().unwrap_or(Value::Array(vec![])),
			);
		},

		None => {
			dev_log!(
				"diagnostic",
				"getBootMarks: response for unknown request {}",
				RequestID
			);
		},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Diagnostic:BootMarks",
		),
	)
}

use serde_json::Value;

use crate::dev_log;
