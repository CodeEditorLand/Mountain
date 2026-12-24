//! # LibraryMountain::Environment::Core::SubscriptionProvider::Subscriptions: static

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};
use parking_lot::Mutex;

/// Channel -> set of listener handles.
pub(in super::super) static Const:OnceLock<Mutex<BTreeMap<String, BTreeSet<u32>>>> =
	OnceLock::new();
