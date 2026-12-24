//! # LibraryMountain::Environment::Core::SubscriptionProvider::ClearAll: fn

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};
use parking_lot::Mutex;
use super::Registry;

/// Drops every recorded subscription on every channel; called when the Cocoon
/// host is spawned or killed.
pub fn Fn() { Registry::Fn().lock().clear(); }
