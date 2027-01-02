//! # LibraryMountain::Environment::Core::SubscriptionProvider::Unsubscribe: removes `ListenerHandle` from `Channel`

/// Removes `ListenerHandle` from `Channel`.
pub fn Fn(Channel: &str, ListenerHandle: u32) {
	let mut Guard = Registry::Fn().lock();

	if let Some(Handles) = Guard.get_mut(Channel) {
		Handles.remove(&ListenerHandle);

		if Handles.is_empty() {
			Guard.remove(Channel);
		}
	}
}

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
