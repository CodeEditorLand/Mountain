//! # LibraryMountain::Environment::Core::SubscriptionProvider::Registry: fn

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};
use parking_lot::Mutex;
use super::super::Model::Subscriptions;

/// Returns the initialised subscription map.
pub(in super::super) fn Fn() -> &'static Mutex<BTreeMap<String, BTreeSet<u32>>> {
	Subscriptions::Const.get_or_init(|| Mutex::new(BTreeMap::new()))
}
