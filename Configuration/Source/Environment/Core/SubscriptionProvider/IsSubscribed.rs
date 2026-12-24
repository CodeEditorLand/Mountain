//! # LibraryMountain::Environment::Core::SubscriptionProvider::IsSubscribed: fn

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};
use parking_lot::Mutex;
use super::Registry;

/// Returns whether `ListenerHandle` is recorded for `Channel` (diagnostic
/// reader; not consulted for delivery).
pub fn Fn(Channel:&str, ListenerHandle:u32) -> bool {
	Registry::Fn()
		.lock()
		.get(Channel)
		.map(|Handles| Handles.contains(&ListenerHandle))
		.unwrap_or(false)
}
