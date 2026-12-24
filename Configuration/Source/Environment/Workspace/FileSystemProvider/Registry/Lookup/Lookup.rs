//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Lookup: leaf

/// Returns the registration for `Scheme`, if any.
pub fn Fn(Scheme:&str) -> Option<Registration> {
	let Normalized = Scheme.trim().to_ascii_lowercase();

	Registry.read().ByScheme.get(&Normalized).cloned()
}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use crate::Environment::Workspace::FileSystemProvider::Registry::Types::Registration::Struct as Registration;
use crate::Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry;
