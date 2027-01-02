//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::KeyOf: builds the cache key for one `(extension, view type)` pair

/// Builds the cache key for one `(extension, view type)` pair.
pub(crate) fn Fn(ExtensionIdentifier: &str, ViewType: &str) -> String {
	format!("{}\u{1f}{}", ExtensionIdentifier, ViewType)
}

use std::{
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::{
	super::State::{
		Cache::Fn as Cache,
		CacheCapacity::Const as CacheCapacity,
		Entry::StateEntryRowType as Entry,
	},
	Clear::Fn as Clear,
	Get::Fn as Get,
	Put::Fn as Put,
};
use self::Fn as KeyOf;
