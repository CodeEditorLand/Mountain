//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::UnsupportedSchemeMessage: leaf

/// The human-readable reason returned for a scheme with no provider.
pub fn Fn(Scheme:&str) -> String {

	format!("No file system provider registered for scheme '{}'", Scheme)
}

use std::collections::HashMap;

use once_cell::sync::Lazy;

use parking_lot::RwLock;

use serde_json::{Value, json};

use crate::dev_log;
