//! # LibraryMountain::Vine::Client::Dispatch::SubscribeNotifications: subscribe to fan-out
//!
//! ## Contract
//!
//! - `Fn() -> tokio::sync::broadcast::Receiver<NotificationFrame::Struct>`:
//!   delegates to `Vine::Client::Dispatch::SubscribeNotifications::Fn` and
//!   returns a fresh receiver on the canonical broadcast channel.
//! - `MUST` deliver only notifications fanned out after the call: broadcast
//!   semantics, no historical replay.
//!
//! ## Limits
//!
//! - Dropping the receiver unsubscribes; missed notifications are not replayed
//!   and there is no per-subscriber filtering.

/// Returns a fresh receiver on the canonical notification broadcast.
///
/// Only frames published after this call are delivered.
pub fn Fn() -> tokio::sync::broadcast::Receiver<
	Vine::Client::Contract::NotificationFrame::Struct,

> {

	Vine::Client::Dispatch::SubscribeNotifications::Fn()
}
