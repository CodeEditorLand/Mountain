//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Components::ResourceFrom: builds URI components for a request argument, preferring a raw URI object in `Raw` and falling back to parsing `FallbackText`

/// Builds URI components for a request argument, preferring a raw URI object
/// in `Raw` and falling back to parsing `FallbackText`.
pub fn Fn(Raw: Option<&Value>, FallbackText: &str) -> Value {
	if let Some(RawValue) = Raw {
		if let Some(Found) = FindURIObject(RawValue) {
			return Found;
		}
	}

	Components(FallbackText)
}

use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};

use crate::dev_log;
use super::{Components::Fn as Components, FindURIObject::Fn as FindURIObject};
