//! # LibraryMountain::Environment::Core::SubscriptionProvider::ClearAll: fn

/// Drops every recorded subscription on every channel; called when the Cocoon
/// host is spawned or killed.
pub fn Fn() { Registry::Fn().lock().clear(); }

use std::sync::OnceLock;

use parking_lot::Mutex;

use super::Registry;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
