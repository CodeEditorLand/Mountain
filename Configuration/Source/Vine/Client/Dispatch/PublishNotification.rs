//! # LibraryMountain::Vine::Client::Dispatch::PublishNotification: fan out one notification
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Method>, <Parameters>)`: builds a
//!   `Vine::Client::Contract::NotificationFrame::Struct` with a fresh sequence,
//!   `Vine::DevLog::Now::Fn()` timestamp and direction `Outbound`, and sends it
//!   on `Vine::Client::State::Shared::Registry::NotificationBroadcast::Const`
//!   so every `SubscribeNotifications` receiver sees it.
//! - `MUST NOT` stall the producer: the broadcast `send` result is discarded
//!   (no receivers simply drops the frame).
//!
//! ## Limits
//!
//! - Does not send anything on the wire; use `SendNotification` for the gRPC
//!   call (which publishes its own frame after the send succeeds).
//! - Does not report dropped frames or lagging subscribers; Vine's recv loops
//!   call `ReportNotificationLag` for that.

/// Publishes one outgoing notification frame on Vine's broadcast channel.
pub fn Fn(SideCarIdentifier:&str, Method:&str, Parameters:&Value) {

	let _ = Shared::Registry::NotificationBroadcast::Const.send(
		NotificationFrame::Struct {
			Direction:NotificationFrame::Direction::Enum::Outbound,

			Method:Method.to_string(),

			Parameters:Parameters.clone(),

			Sequence:NotificationFrame::NextSequence::Fn(),

			SideCarIdentifier:SideCarIdentifier.to_string(),

			TimestampNanos:DevLog::Now::Fn(),
		},
	);
}

#[cfg(test)]
mod Test {
	#[test]
	fn PublishNotification_Fans_Out_On_Shared_Broadcast() {
		let mut Receiver = Vine::Client::Dispatch::SubscribeNotifications::Fn();

		// Drain any frames published by other tests before asserting.
		while Receiver.try_recv().is_ok() {}

		let Parameters = json!({ "uri": "file:///tmp/a.rs" });

		Fn("cocoon-main", "$onDidChangeTextDocument", &Parameters);

		let Frame = Receiver.try_recv().expect("published frame");

		assert_eq!(
			Frame.Direction,

			NotificationFrame::Direction::Enum::Outbound
		);

		assert_eq!(Frame.SideCarIdentifier, "cocoon-main");

		assert_eq!(Frame.Method, "$onDidChangeTextDocument");

		assert_eq!(Frame.Parameters, Parameters);

		// The mux helper delegates to the same broadcast.
		super::super::PublishNotificationFromMux::Fn(
			"cocoon-main",

			"$onMux",

			&json!({}),
		);

		let Mux_Frame = Receiver.try_recv().expect("mux frame");

		assert_eq!(Mux_Frame.Method, "$onMux");

		assert_eq!(
			Mux_Frame.Direction,

			NotificationFrame::Direction::Enum::Outbound
		);
	}

	use serde_json::json;

	use super::*;
}

use serde_json::Value;

use Vine::{
	Client::{Contract::NotificationFrame, State::Shared},
	DevLog,
};
