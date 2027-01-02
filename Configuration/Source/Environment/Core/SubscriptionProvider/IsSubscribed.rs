//! # LibraryMountain::Environment::Core::SubscriptionProvider::IsSubscribed: returns whether `ListenerHandle` is recorded for `Channel` (diagnostic reader; not consulted for delivery)

/// Returns whether `ListenerHandle` is recorded for `Channel` (diagnostic
/// reader; not consulted for delivery).
pub fn Fn(Channel: &str, ListenerHandle: u32) -> bool {
	Registry::Fn()
		.lock()
		.get(Channel)
		.map(|Handles| Handles.contains(&ListenerHandle))
		.unwrap_or(false)
}

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
