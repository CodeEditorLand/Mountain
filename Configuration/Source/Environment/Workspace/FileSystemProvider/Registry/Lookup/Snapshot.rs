//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Snapshot: returns a snapshot of every registered provider

/// Returns a snapshot of every registered provider.
pub fn Fn() -> Vec<Registration> {
	Registry.read().ByScheme.values().cloned().collect()
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::{
	Environment::Workspace::FileSystemProvider::Registry::{
		State::Registry::Const as Registry,
		Types::Registration::TypesRegistration as Registration,
	},
	dev_log,
};
