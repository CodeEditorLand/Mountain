//! # LibraryMountain::Environment::Core::SubscriptionProvider::Subscriptions: static

/// Channel -> set of listener handles.
pub(crate) static Const:OnceLock<Mutex<BBTreeMap<String, BBTreeSet<u32>>>> =
	OnceLock::new();

use std::sync::OnceLock;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use parking_lot::Mutex;
