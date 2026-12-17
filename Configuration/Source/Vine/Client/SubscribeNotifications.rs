//! # Mountain::Vine::Client::SubscribeNotifications
//!
//! ## What this is
//!
//! Subscribes to the global notification fan-out: each call returns a fresh
//! receiver observing only notifications fanned out after subscribe time
//! (broadcast semantics, no historical replay); dropping it unsubscribes.
//!
//! ## What it refuses
//!
//! - Historical replay: missed notifications are not delivered.

/// Public entry point for this module.
pub fn Fn() -> tokio::sync::broadcast::Receiver<::Vine::Client::NotificationFrame::Struct> {
	::Vine::Client::SubscribeNotifications::Fn()
}
