//! # LibraryMountain::Environment::Core::SubscriptionProvider::Subscribe: records `ListenerHandle` as a subscriber of `Channel` in the reserved registry; recording never schedules or delivers an event

/// Records `ListenerHandle` as a subscriber of `Channel` in the reserved
/// registry; recording never schedules or delivers an event.
pub fn Fn(Channel: &str, ListenerHandle: u32) {
	Registry::Fn()
		.lock()
		.entry(Channel.to_string())
		.or_default()
		.insert(ListenerHandle);
}

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
