//! # LibraryMountain::Binary::IPC::Workspace::VineSubscribeCommand::VineSubscribeNotifications: subscribe to Vine notifications
//!
//! ## Contract
//!
//! - `vine_subscribe_notifications(Channel<NotificationFramePayload::VineSubscribeCommandNotificationFramePayload>)
//!   -> Result<usize, String>`: returns a fresh broadcast subscription, spawns
//!   a drain task onto the Tauri channel and returns the post-subscribe
//!   subscriber count.
//! - `MUST NOT` block the Vine producer: a slow subscriber drops the oldest
//!   frames (capacity 4096) and reports the gap via `ReportNotificationLag`.
//!
//! ## Limits
//!
//! - Never returns `Err`.
//! - A closed channel ends the drain task; frames published before subscribe
//!   are not replayed.
//! - `External contract:` the `#[tauri::command]` name is the wire name.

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
	channel: Channel<
		NotificationFramePayload::VineSubscribeCommandNotificationFramePayload,
	>,
) -> Result<usize, String> {
	let mut Receiver = SubscribeNotifications();

	let SubscriberCount = Vine::Client::Lifecycle::SubscriberCount::Fn();

	dev_log!(
		"grpc",
		"[VineSubscribe] webview subscribed; total_subscribers={}",
		SubscriberCount
	);

	Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
		loop {
			match Receiver.recv().await {
				Ok(Frame) => {
					match channel.send(NotificationFramePayload::VineSubscribeCommandNotificationFramePayload {
						method:Frame.Method,
						parameters:Frame.Parameters,
						side_car_identifier:Frame.SideCarIdentifier,
						timestamp_nanos:Frame.TimestampNanos,
					}) {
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
					Vine::Client::State::Shared::Operations::ReportNotificationLag::Fn(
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
	}).expect("Hosted::Execution spawn requires a Tokio runtime");

	Ok(SubscriberCount)
}

use tauri::ipc::Channel;
use Vine::Client::Dispatch::SubscribeNotifications::Fn as SubscribeNotifications;

use super::NotificationFramePayload;
use crate::dev_log;
