//! # Mountain::Binary::IPC::VineSubscribeCommand: Vine notification IPC commands
//!
//! ## Contract
//!
//! - `vine_subscribe_notifications(Channel<NotificationFramePayload>) ->
//!   Result<usize, String>`: returns a fresh broadcast subscription, spawns a
//!   drain task onto the Tauri channel and returns the post-subscribe
//!   subscriber count.
//! - `vine_subscriber_count() -> Result<usize, String>`: returns the active
//!   broadcast subscriber count.
//! - `MUST NOT` block the Vine producer: a slow subscriber drops the oldest
//!   frames (capacity 4096) and reports the gap via `ReportNotificationLag`.
//!
//! ## Limits
//!
//! - Never returns `Err`: both commands always return `Ok`.
//! - A closed channel ends the drain task; frames published before subscribe
//!   are not replayed.
//! - `External contract:` the `#[tauri::command]` names are the wire names.

use serde::Serialize;
use serde_json::Value;
use tauri::ipc::Channel;
use Vine::Client::SubscribeNotifications::Fn as SubscribeNotifications;

use crate::dev_log;

/// Webview-facing subset of `Vine::Client::NotificationFrame` with camelCase
/// field names per Land's wire convention.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationFramePayload {
	/// Originating sidecar identifier (e.g. `cocoon-main`).
	pub side_car_identifier:String,

	/// gRPC method name for this notification.
	pub method:String,

	/// JSON payload deserialised from the wire.
	pub parameters:Value,

	/// Process-relative nanosecond timestamp at fan-out time.
	pub timestamp_nanos:u64,
}

/// Subscribe to the Vine notification broadcast.
///
/// Each call returns a fresh subscription (own broadcast::Receiver) and spawns
/// a tokio task that drains the receiver onto the supplied Tauri Channel until
/// the webview drops it. Drop-oldest at capacity 4096; slow subscribers may
/// see gaps but never block the producer.
///
/// Returns the current subscriber count (post-subscribe) so the frontend can
/// verify the channel is registered. Never returns `Err`.
#[tauri::command]
pub async fn vine_subscribe_notifications(
	channel:Channel<NotificationFramePayload>,
) -> Result<usize, String> {
	let mut Receiver = SubscribeNotifications();

	let SubscriberCount = Vine::Client::SubscriberCount::Fn();

	dev_log!(
		"grpc",
		"[VineSubscribe] webview subscribed; total_subscribers={}",
		SubscriberCount
	);

	tokio::spawn(async move {
		loop {
			match Receiver.recv().await {
				Ok(Frame) => {
					let Payload = NotificationFramePayload {
						method:Frame.Method,
						parameters:Frame.Parameters,
						side_car_identifier:Frame.SideCarIdentifier,
						timestamp_nanos:Frame.TimestampNanos,
					};

					match channel.send(Payload) {
						Ok(()) => {},
						Err(Error) => {
							// Channel closed - the webview disposed its
							// subscription. Exit the drain task.
							dev_log!(
								"grpc",
								"[VineSubscribe] channel closed ({}); ending \
								 drain task",
								Error
							);

							break;
						},
					}
				},
				Err(tokio::sync::broadcast::error::RecvError::Lagged(N)) => {
					// Subscriber fell behind; drop-oldest semantics.
					// Surface the gap count so the consumer can decide
					// whether to refresh state.
					Vine::Client::Shared::ReportNotificationLag(
						"VineSubscribeCommand(webview)",
						N,
					);
				},
				Err(tokio::sync::broadcast::error::RecvError::Closed) => {
					// Producer side closed (process shutdown).
					break;
				},
			}
		}
	});

	Ok(SubscriberCount)
}

/// Diagnostic: how many active subscribers exist on the broadcast.
///
/// Useful from the frontend for verifying that prior subscriptions have not
/// leaked across reloads. Never returns `Err`.
#[tauri::command]
pub async fn vine_subscriber_count() -> Result<usize, String> {
	Ok(Vine::Client::SubscriberCount::Fn())
}
