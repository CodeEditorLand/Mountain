//! # LibraryMountain::Vine::Client::Lifecycle::SubscriberCount: active broadcast subscribers
//!
//! ## Contract
//!
//! - `Fn() -> usize`: delegates to
//!   `Vine::Client::Lifecycle::SubscriberCount::Fn` and returns
//!   `NOTIFICATION_BROADCAST.receiver_count()`.
//!
//! ## Limits
//!
//! - Diagnostic only: the count names no subscriber and proves nothing about
//!   which component holds a receiver; a dropped receiver stops counting.

/// Returns the number of active broadcast subscribers (diagnostic).
pub fn Fn() -> usize { Vine::Client::Lifecycle::SubscriberCount::Fn() }
