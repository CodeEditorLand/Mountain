//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Lookup: returns the registration for `Scheme`, if any

/// Returns the registration for `Scheme`, if any.
pub fn Fn(Scheme: &str) -> Option<Registration> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	Registry.read().ByScheme.get(&Normalized).cloned()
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
