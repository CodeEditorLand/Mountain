//! # LibraryMountain::Environment::WebviewProvider::Cache: webview content cache
//!
//! ## Contract
//!
//! - `Get(<ExtensionIdentifier>, <ViewType>) -> Option<String>`: returns the
//!   last HTML cached for that `(extension, view type)` pair, if any.
//! - `Put(<ExtensionIdentifier>, <ViewType>, <HTML>)`: stores the HTML for
//!   that pair, replacing an existing entry and evicting the oldest entry when
//!   the cache is at capacity (64 entries).
//! - `Clear()`: drops every cached entry.
//! - `MUST` be process-wide and bounded so repeated panel open/close cycles do
//!   not grow memory without limit.
//!
//! ## Limits
//!
//! - In-memory only: entries do not survive a process restart.
//! - Eviction is by oldest insertion timestamp, not true LRU; `Get` does not
//!   refresh the timestamp.
//! - A key is an opaque `(extension, view type)` pair; panels with the same
//!   pair share one cached payload even if their other options differ.
//!
//! Because: creating a webview panel used to start from an empty document
//! after every close/reopen; caching the last HTML lets the next panel of the
//! same kind paint immediately while the extension re-renders.

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
	time::Instant,
};

/// Maximum number of cached `(extension, view type)` payloads.
const CacheCapacity:usize = 64;

/// One cached webview payload and its insertion time.
struct Entry {
	/// Last HTML set for the pair.
	HTML:String,

	/// Instant the entry was inserted or replaced.
	StoredAt:Instant,
}

/// Returns the process-wide cache map.
fn Cache() -> &'static Mutex<HashMap<String, Entry>> {
	static Store:OnceLock<Mutex<HashMap<String, Entry>>> = OnceLock::new();

	Store.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Builds the cache key for one `(extension, view type)` pair.
fn KeyOf(ExtensionIdentifier:&str, ViewType:&str) -> String {
	format!("{}\u{1f}{}", ExtensionIdentifier, ViewType)
}

/// Returns the cached HTML for the pair, if any.
pub(super) fn Get(
	ExtensionIdentifier:&str,
	ViewType:&str,
) -> Option<String> {
	Cache()
		.lock()
		.ok()?
		.get(&KeyOf(ExtensionIdentifier, ViewType))
		.map(|Entry| Entry.HTML.clone())
}

/// Stores `HTML` for the pair, evicting the oldest entry at capacity.
pub(super) fn Put(
	ExtensionIdentifier:&str,
	ViewType:&str,
	HTML:&str,
) {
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

	let _ = Guard.insert(
		Key,
		Entry { HTML:HTML.to_string(), StoredAt:Instant::now() },
	);
}

/// Drops every cached payload.
#[allow(dead_code)]
pub(super) fn Clear() {
	if let Ok(mut Guard) = Cache().lock() {
		Guard.clear();
	}
}

#[cfg(test)]
mod Test {
	use super::*;
	use std::time::Duration;

	/// Put stores, replaces and clears one pair; the key includes both parts.
	#[test]
	fn put_get_replace_and_clear() {
		Clear();

		assert_eq!(Get("ext", "view"), None);

		Put("ext", "view", "<p>one</p>");

		assert_eq!(Get("ext", "view"), Some("<p>one</p>".to_string()));

		assert_eq!(Get("ext", "other"), None);

		Put("ext", "view", "<p>two</p>");

		assert_eq!(Get("ext", "view"), Some("<p>two</p>".to_string()));

		Clear();

		assert_eq!(Get("ext", "view"), None);
	}

	/// The bounded cache evicts the oldest insertion when a new pair arrives at
	/// capacity.
	#[test]
	fn evicts_the_oldest_entry_at_capacity() {
		Clear();

		for Index in 0..CacheCapacity {
			Put("ext", &format!("view-{Index}"), &format!("html-{Index}"));

			if Index == 0 {
				std::thread::sleep(Duration::from_millis(1));
			}
		}

		Put("ext", "view-new", "html-new");

		assert_eq!(Get("ext", "view-0"), None, "oldest entry is evicted");

		assert_eq!(
			Get("ext", "view-new"),
			Some("html-new".to_string()),
			"new entry is stored"
		);

		Clear();
	}
}
