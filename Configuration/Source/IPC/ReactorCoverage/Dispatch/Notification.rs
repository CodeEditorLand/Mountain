//! # LibraryMountain::IPC::ReactorCoverage::Dispatch::Notification: fast fire-and-forget delegation
//!
//! ## Contract
//!
//! - `Fn(command, payload)` MUST check `IsClientConnected::Fn("cocoon-main")`
//!   without waiting for the connection.
//! - When disconnected it MUST return a fast `Discard::Ack` null
//!   acknowledgement with reason `"Coverage:NotificationNotConnected"`.
//! - When connected it MUST call
//!   `Vine::Client::Dispatch::SendNotification::Fn("cocoon-main".to_string(),
//!   command.to_string(), payload)` and return `Discard::Ack` with reason
//!   `"Coverage:NotificationDelegated"` on success.
//! - A failed send MUST record `(command, Decision::Delegate,
//!   "DelegateNotificationFailed")` in `Gap::Ring::Fn()` and return a
//!   structured error naming the method, the ext-host, the error and the
//!   cumulative gap total.
//!
//! ## Limits
//!
//! - Fire-and-forget only: the peer acknowledgement is never awaited and no
//!   per-event task is spawned.
//! - A disconnected notification is acknowledged rather than queued; no
//!   unbounded buffer exists.

use serde_json::Value;

use Reactor::Coverage::Decision;

use Store::Foundation::Discard::{self, Reason::Struct as Reason};

use crate::IPC::ReactorCoverage::Gap;

/// Send one notification to the `cocoon-main` ext-host without waiting for a
/// reply.
pub async fn Fn(command:&str, Payload:Value) -> Result<Value, String> {

	if !crate::Vine::Client::Connection::IsClientConnected::Fn("cocoon-main") {
		return Discard::Ack::Fn(Reason::New(
			"Coverage:NotificationNotConnected",
		));
	}

	match crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		command.to_string(),

		Payload,
	)
	.await
	{
		Ok(()) => {
			Discard::Ack::Fn(Reason::New("Coverage:NotificationDelegated"))
		},

		Err(Error) => {
			let gaps = Gap::Ring::Fn();

			gaps.record(
				command,

				Decision::Delegate,

				"DelegateNotificationFailed",
			);

			Err(format!(
				"IPC coverage delegate: notification '{}' delegated to ext-host \
				 'cocoon-main' failed: {:?} (route=Delegate, gap_total={})",
				command,

				Error,

				gaps.total()
			))
		},
	}
}
