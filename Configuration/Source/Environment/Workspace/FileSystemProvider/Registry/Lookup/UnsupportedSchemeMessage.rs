//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::UnsupportedSchemeMessage: the human-readable reason returned for a scheme with no provider

/// The human-readable reason returned for a scheme with no provider.
pub fn Fn(Scheme: &str) -> String {
	format!("No file system provider registered for scheme '{}'", Scheme)
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
