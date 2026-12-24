//! # LibraryMountain::Environment::Core::SubscriptionProvider::Access: subscription operations
//!
//! Router for the shared registry accessor and subscription operations; each
//! child owns one operation.

/// Registry.
#[path = "Registry.rs"]
pub mod Registry;

/// Subscribe.
#[path = "Subscribe.rs"]
pub mod Subscribe;

/// Unsubscribe.
#[path = "Unsubscribe.rs"]
pub mod Unsubscribe;

/// IsSubscribed.
#[path = "IsSubscribed.rs"]
pub mod IsSubscribed;

/// Subscribers.
#[path = "Subscribers.rs"]
pub mod Subscribers;

/// Clear.
#[path = "Clear.rs"]
pub mod Clear;

/// ClearAll.
#[path = "ClearAll.rs"]
pub mod ClearAll;

/// Channels.
#[path = "Channels.rs"]
pub mod Channels;
