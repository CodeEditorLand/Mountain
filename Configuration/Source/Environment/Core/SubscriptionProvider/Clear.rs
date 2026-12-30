//! # LibraryMountain::Environment::Core::SubscriptionProvider::Clear: fn

/// Drops every subscription for `Channel`.
pub fn Fn(Channel:&str) { Registry::Fn().lock().remove(Channel); }

use std::sync::OnceLock;

use parking_lot::Mutex;

use super::Registry;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
