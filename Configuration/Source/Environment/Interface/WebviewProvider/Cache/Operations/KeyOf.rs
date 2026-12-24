//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::KeyOf: leaf

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::super::State::CacheCapacity::Const as CacheCapacity;
use super::super::State::Entry::Struct as Entry;
use super::super::State::Cache::Fn as Cache;
use self::Fn as KeyOf;
use super::Get::Fn as Get;
use super::Put::Fn as Put;
use super::Clear::Fn as Clear;
/// Builds the cache key for one `(extension, view type)` pair.
pub(in crate::Environment::Interface::WebviewProvider::Support::Cache) fn Fn(ExtensionIdentifier:&str, ViewType:&str) -> String {
	format!("{}\u{1f}{}", ExtensionIdentifier, ViewType)
}
