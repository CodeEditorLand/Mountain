//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::Get: leaf

/// Returns the cached HTML for the pair, if any.
pub(crate) fn Fn(ExtensionIdentifier:&str, ViewType:&str) -> Option<String> {
	Cache()
		.lock()
		.ok()?
		.get(&KeyOf(ExtensionIdentifier, ViewType))
		.map(|Entry| Entry.HTML.clone())
}

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::super::State::CacheCapacity::Const as CacheCapacity;
use super::super::State::Entry::Struct as Entry;
use super::super::State::Cache::Fn as Cache;
use super::KeyOf::Fn as KeyOf;
use self::Fn as Get;
use super::Put::Fn as Put;
use super::Clear::Fn as Clear;
