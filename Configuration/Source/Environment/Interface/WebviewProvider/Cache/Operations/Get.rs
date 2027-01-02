//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::Get: returns the cached HTML for the pair, if any

/// Returns the cached HTML for the pair, if any.
pub(crate) fn Fn(ExtensionIdentifier: &str, ViewType: &str) -> Option<String> {
	Cache()
		.lock()
		.ok()?
		.get(&KeyOf(ExtensionIdentifier, ViewType))
		.map(|Entry| Entry.HTML.clone())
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
	KeyOf::Fn as KeyOf,
	Put::Fn as Put,
};
use self::Fn as Get;
