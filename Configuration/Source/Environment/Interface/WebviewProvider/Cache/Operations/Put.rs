//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::Put: leaf

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

use super::super::State::CacheCapacity::Const as CacheCapacity;
use super::super::State::Entry::Struct as Entry;
use super::super::State::Cache::Fn as Cache;
use super::KeyOf::Fn as KeyOf;
use super::Get::Fn as Get;
use self::Fn as Put;
use super::Clear::Fn as Clear;
/// Stores `HTML` for the pair, evicting the oldest entry at capacity.
pub(in crate::Environment::Interface::WebviewProvider) fn Fn(ExtensionIdentifier:&str, ViewType:&str, HTML:&str) {
	let Ok(mut Guard) = Cache().lock() else {
		return;
	};

	let Key = KeyOf(ExtensionIdentifier, ViewType);

	if Guard.len() >= CacheCapacity && !Guard.contains_key(&Key) {
		if let Some(OldestKey) = Guard
			.iter()
			.min_by_key(|(_, Entry)| Entry.StoredAt)
			.map(|(Key, _)| Key.clone())
		{
			let _ = Guard.remove(&OldestKey);
		}
	}

	let _ = Guard
		.insert(Key, Entry { HTML:HTML.to_string(), StoredAt:Instant::now() });
}
