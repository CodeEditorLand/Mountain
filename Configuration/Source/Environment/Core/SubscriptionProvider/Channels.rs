//! # LibraryMountain::Environment::Core::SubscriptionProvider::Channels: fn

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};
use parking_lot::Mutex;
use super::Registry;

/// Returns every channel with at least one recorded subscription (diagnostic
/// reader; not consulted for delivery).
pub fn Fn() -> Vec<String> { Registry::Fn().lock().keys().cloned().collect() }
