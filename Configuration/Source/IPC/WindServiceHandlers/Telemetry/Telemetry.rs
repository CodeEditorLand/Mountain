//! # LibraryMountain::IPC::WindServiceHandlers::Telemetry::Telemetry: telemetry appender channels
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers the
//!   telemetry appender channels:
//!   - `telemetryAppender:log(event)`: forwards the event payload to
//!     `dev_log!("telemetry", ...)` and acks `Telemetry:Logged`;
//!   - `telemetryAppender:flush()`: acks `Telemetry:Flushed`;
//!   - `customEndpointTelemetry:publicLog(name, data)` and
//!     `customEndpointTelemetry:publicLogError(name, data)`: forward to
//!     `dev_log!("telemetry", ...)` and ack `Telemetry:CustomEndpoint`;
//!   - unknown `telemetryAppender:*` / `customEndpointTelemetry:*` commands
//!     return `None`.
//! - `MUST` never send events off-device: both channels are local log
//!   forwarding only (mechanism: `dev_log!` is the only sink).
//!
//! ## Limits
//!
//! - Does not batch, persist or upload telemetry; `flush` is a synchronous ack
//!   because the local log sink is unbuffered per line.
//! - Payloads are serialised to JSON text for the log line and truncated by
//!   `dev_log!` filtering like every other dev-log tag.

/// Dispatches one telemetry appender command, or `None` when unknown.
pub fn Route(
	Command:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"telemetryAppender:log" => {
			dev_log!(
				"telemetry",
				"[Telemetry] log {}",
				Arguments
					.first()
					.map(|Each| Each.to_string())
					.unwrap_or_else(|| "null".to_string())
			);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Telemetry:Logged",
				),
			))
		},

		"telemetryAppender:flush" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Telemetry:Flushed",
				),
			))
		},

		"customEndpointTelemetry:publicLog"
		| "customEndpointTelemetry:publicLogError" => {
			let Data = Arguments
				.get(1)
				.map(|Each| Each.to_string())
				.unwrap_or_else(|| "null".to_string());

			dev_log!(
				"telemetry",
				"[Telemetry] {} {} {}",
				Command.trim_start_matches("customEndpointTelemetry:"),
				Arguments
					.first()
					.and_then(Value::as_str)
					.unwrap_or("<unnamed>"),
				Data
			);

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Telemetry:CustomEndpoint",
				),
			))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn Telemetry_Appender_Forwards_To_Log() {
		assert!(
			Route("telemetryAppender:log", &[json!({ "eventName": "x" })])
				.expect("log arm")
				.is_ok()
		);

		assert!(
			Route("telemetryAppender:flush", &[]).expect("flush arm").is_ok()
		);

		assert!(
			Route(
				"customEndpointTelemetry:publicLog",
				&[json!("name"), json!({ "k": 1 })]
			)
			.expect("public arm")
			.is_ok()
		);

		assert!(
			Route("customEndpointTelemetry:publicLogError", &[json!("err")])
				.expect("error arm")
				.is_ok()
		);

		assert!(Route("telemetryAppender:unknown", &[]).is_none());

		assert!(Route("customEndpointTelemetry:unknown", &[]).is_none());
	}

	use serde_json::json;

	use super::*;
}

use serde_json::Value;

use crate::dev_log;
