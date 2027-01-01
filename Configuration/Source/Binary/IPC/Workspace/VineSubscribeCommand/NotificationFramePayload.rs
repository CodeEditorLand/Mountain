//! # LibraryMountain::Binary::IPC::Workspace::VineSubscribeCommand::NotificationFramePayload: webview frame payload
//!
//! ## Contract
//!
//! - `VineSubscribeCommandNotificationFramePayload`: webview-facing subset of
//!   `Vine::Client::Contract::NotificationFrame::ContractNotificationFrame`
//!   with camelCase field names per Land's wire convention.
//!
//! ## Limits
//!
//! - Carries data only; no behaviour.

/// Webview-facing subset of
/// `Vine::Client::Contract::NotificationFrame::ContractNotificationFrame`
/// with camelCase field names per Land's wire convention.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VineSubscribeCommandNotificationFramePayload {
	/// Originating sidecar identifier (e.g. `cocoon-main`).
	pub side_car_identifier: String,

	/// gRPC method name for this notification.
	pub method: String,

	/// JSON payload deserialised from the wire.
	pub parameters: Value,

	/// Process-relative nanosecond timestamp at fan-out time.
	pub timestamp_nanos: u64,
}

use serde::Serialize;
use serde_json::Value;
