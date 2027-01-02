//! # LibraryMountain::Environment::Core::SubscriptionProvider::Channels: returns every channel with at least one recorded subscription (diagnostic reader; not consulted for delivery)

/// Returns every channel with at least one recorded subscription (diagnostic
/// reader; not consulted for delivery).
pub fn Fn() -> Vec<String> { Registry::Fn().lock().keys().cloned().collect() }

use std::sync::OnceLock;

use parking_lot::Mutex;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Registry;
