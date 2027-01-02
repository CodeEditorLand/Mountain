//! # LibraryMountain::Environment::Core::SubscriptionProvider::Clear: drops every subscription for `Channel`

/// Drops every subscription for `Channel`.
pub fn Fn(Channel: &str) { Registry::Fn().lock().remove(Channel); }

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
