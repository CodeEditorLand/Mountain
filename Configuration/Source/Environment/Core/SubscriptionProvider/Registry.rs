//! # LibraryMountain::Environment::Core::SubscriptionProvider::Registry: fn

/// Returns the initialised subscription map.
pub(crate) fn Fn() -> &'static Mutex<BTreeMap<String, BTreeSet<u32>>> {

	Subscriptions::Const.get_or_init(|| Mutex::new(BTreeMap::new()))
}

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};

use parking_lot::Mutex;

use super::super::Model::Subscriptions;
