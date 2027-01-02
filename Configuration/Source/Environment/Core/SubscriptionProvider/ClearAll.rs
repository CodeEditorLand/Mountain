//! # LibraryMountain::Environment::Core::SubscriptionProvider::ClearAll: drops every recorded subscription on every channel; called when the Cocoon host is spawned or killed

/// Drops every recorded subscription on every channel; called when the Cocoon
/// host is spawned or killed.
pub fn Fn() { Registry::Fn().lock().clear(); }

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
