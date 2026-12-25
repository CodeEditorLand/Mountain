//! # LibraryMountain::Environment::Core::SubscriptionProvider::Clear: fn

/// Drops every subscription for `Channel`.
pub fn Fn(Channel:&str) { Registry::Fn().lock().remove(Channel); }

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};

use parking_lot::Mutex;

use super::Registry;
