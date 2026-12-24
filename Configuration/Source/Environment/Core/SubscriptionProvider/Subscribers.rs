//! # LibraryMountain::Environment::Core::SubscriptionProvider::Subscribers: fn

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};
use parking_lot::Mutex;
use super::Registry;

/// Returns every listener handle recorded for `Channel` (diagnostic reader;
/// not consulted for delivery).
pub fn Fn(Channel:&str) -> Vec<u32> {
	Registry::Fn()
		.lock()
		.get(Channel)
		.map(|Handles| Handles.iter().copied().collect())
		.unwrap_or_default()
}
