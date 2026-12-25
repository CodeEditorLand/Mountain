//! # LibraryMountain::Environment::Core::SubscriptionProvider::Subscriptions: static

/// Channel -> set of listener handles.
pub(crate) static Const:OnceLock<Mutex<BTreeMap<String, BTreeSet<u32>>>> =
	OnceLock::new();

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};

use parking_lot::Mutex;
