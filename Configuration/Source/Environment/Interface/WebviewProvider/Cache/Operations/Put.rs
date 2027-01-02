//! # LibraryMountain::Environment::Interface::WebviewProvider::Cache::Operations::Put: stores `HTML` for the pair, evicting the oldest entry at capacity

/// Stores `HTML` for the pair, evicting the oldest entry at capacity.
pub(crate) fn Fn(ExtensionIdentifier: &str, ViewType: &str, HTML: &str) {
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

	// swallow-policy: justified: bounded webview HTML cache insert replaces an
	// older entry; the cache is best-effort
	let _ = Guard.insert(
		Key,
		Entry {
			HTML: HTML.to_string(),
			StoredAt: Hosted::Time::Now_Millis::Fn(),
		},
	);
}

use std::sync::{Mutex, OnceLock};

use super::{
	super::State::{
		Cache::Fn as Cache,
		CacheCapacity::Const as CacheCapacity,
		Entry::StateEntryRowType as Entry,
	},
	Clear::Fn as Clear,
	Get::Fn as Get,
	KeyOf::Fn as KeyOf,
};
use self::Fn as Put;
