//! # LibraryMountain::IPC::ReactorCoverage::Dispatch::Delegate: ext-host delegation
//!
//! ## Contract
//!
//! - `Fn(command, arguments, flags)` MUST build the relay payload with
//!   `Utilities::Wire::CocoonPayload::Fn(arguments.to_vec())`.
//! - When `flags.is_notification()` it MUST call `Dispatch::Notification::Fn`
//!   (fire-and-forget, no connection wait, no request timeout).
//! - Otherwise it MUST ensure the `cocoon-main` connection with
//!   `WaitForClientConnection::Fn("cocoon-main", 3000)` only when
//!   `IsClientConnected::Fn("cocoon-main")` is false, then call
//!   `SendRequest::Fn("cocoon-main", command.to_string(), payload, 15000)`.
//! - A successful request MUST return `Ok(response)`; a failed request MUST
//!   record `(command, Decision::Delegate, "DelegateRequestFailed")` in
//!   `Gap::Ring::Fn()` and return a structured error naming the method, the
//!   ext-host, the error and the cumulative gap total.
//!
//! ## Limits
//!
//! - Requests use a fixed 15 second `SendRequest` timeout and a 3 second
//!   connection wait only when disconnected; no retry is attempted.
//! - Only notifications receive a fast acknowledgement on disconnect (see
//!   `Dispatch::Notification`); requests never silently return `null`.

/// Delegate one method to the `cocoon-main` ext-host.
pub async fn Fn(
	command: &str,

	Arguments: &[Value],

	flags: Flags,
) -> Result<Value, String> {
	let Payload = crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::CocoonPayload::Fn(
		Arguments.to_vec(),
	);

	if flags.is_notification() {
		return super::Notification::Fn(command, Payload).await;
	}

	if !Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
		let _ = Vine::Client::Connection::WaitForClientConnection::Fn(
			"cocoon-main",
			3_000,
		)
		.await;
	}

	match Vine::Client::Dispatch::SendRequest::Fn(
		"cocoon-main",
		command.to_string(),
		Payload,
		15_000,
	)
	.await
	{
		Ok(Response) => Ok(Response),

		Err(Error) => {
			let gaps = Gap::Ring::Fn();

			gaps.record(command, Decision::Delegate, "DelegateRequestFailed");

			Err(format!(
				"IPC coverage delegate: request '{}' delegated to ext-host \
				 'cocoon-main' failed: {:?} (route=Delegate, gap_total={})",
				command,
				Error,
				gaps.total()
			))
		},
	}
}

use serde_json::Value;
use Reactor::Coverage::Decision::Decision;
use Reactor::Coverage::Flags::Flags;

use crate::IPC::ReactorCoverage::Gap;
