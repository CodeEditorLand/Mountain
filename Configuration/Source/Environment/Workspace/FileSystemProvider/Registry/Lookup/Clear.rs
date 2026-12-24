//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::Clear: leaf

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;

use crate::Environment::Workspace::FileSystemProvider::Registry::State::Registry::Const as Registry;
/// Removes every registration.
pub fn Fn() {
	let mut Guard = Registry.write();

	Guard.ByScheme.clear();

	Guard.ByHandle.clear();
}
