//! # LibraryMountain::Environment::Core::SubscriptionProvider::Registry: returns the initialised subscription map

/// Returns the initialised subscription map.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, BBTreeSet<u32>>> {
	Subscriptions::Const.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::OnceLock;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use parking_lot::Mutex;

use super::super::Model::Subscriptions;
