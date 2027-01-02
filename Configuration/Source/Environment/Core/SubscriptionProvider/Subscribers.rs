//! # LibraryMountain::Environment::Core::SubscriptionProvider::Subscribers: returns every listener handle recorded for `Channel` (diagnostic reader; not consulted for delivery)

/// Returns every listener handle recorded for `Channel` (diagnostic reader;
/// not consulted for delivery).
pub fn Fn(Channel: &str) -> Vec<u32> {
	Registry::Fn()
		.lock()
		.get(Channel)
		.map(|Handles| Handles.iter().copied().collect())
		.unwrap_or_default()
}

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
