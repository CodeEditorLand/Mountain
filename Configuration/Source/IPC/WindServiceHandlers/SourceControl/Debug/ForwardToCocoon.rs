//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::ForwardToCocoon: debug relay
//!
//! ## Contract
//!
//! - `Fn(tag, command, arguments) -> Result<Value, String>`: forwards a debug
//!   wire command to `cocoon-main` with a 10 s timeout and answers `null` when
//!   Cocoon is disconnected or the RPC fails.
//!
//! ## Limits
//!
//! - Relays only; the caller owns local effect execution.

/// Forwards a command and arguments to `cocoon-main`, answering `null` when
/// Cocoon is disconnected or the RPC fails.
pub(super) async fn Fn(
	tag:&str,

	command:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {

	dev_log!("ipc", "{}: {} (→ Cocoon)", tag, command);

	let payload = CocoonPayload::Fn(arguments);

	if Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
		Ok(Vine::Client::Dispatch::SendRequest::Fn(
			"cocoon-main",

			command.to_string(),

			payload,

			10_000,
		)
		.await
		.unwrap_or(Value::Null))
	} else {
		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"SourceControl:Debug:ForwardToCocoon:Disconnected",
			),
		)
	}
}

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Shared::Utilities::CocoonPayload,
	dev_log,
};
