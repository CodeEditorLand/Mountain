//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Snapshot: leaf

/// Returns a snapshot of every registered provider.
pub fn Fn() -> Vec<Registration> {
	Registry.read().ByScheme.values().cloned().collect()
}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use crate::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::Struct as Registration;
use crate::Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry;
