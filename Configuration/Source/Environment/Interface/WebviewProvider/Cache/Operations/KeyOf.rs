//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::KeyOf: leaf

/// Builds the cache key for one `(extension, view type)` pair.
pub(crate) fn Fn(ExtensionIdentifier:&str, ViewType:&str) -> String {

	format!("{}\u{1f}{}", ExtensionIdentifier, ViewType)
}

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::{
	super::State::{
		Cache::Fn as Cache,
		CacheCapacity::Const as CacheCapacity,
		Entry::Struct as Entry,
	},
	Clear::Fn as Clear,
	Get::Fn as Get,
	Put::Fn as Put,
};

use self::Fn as KeyOf;
