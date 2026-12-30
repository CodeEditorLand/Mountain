//! # LibraryMountain::Environment::Core::SubscriptionProvider::Channels: fn

/// Returns every channel with at least one recorded subscription (diagnostic
/// reader; not consulted for delivery).
pub fn Fn() -> Vec<String> { Registry::Fn().lock().keys().cloned().collect() }

use std::sync::OnceLock;

use parking_lot::Mutex;

use super::Registry;

use bbtree::unsync::{BBTreeMap, BBTreeSet};
