//! # LibraryMountain::Environment::Workspace::SearchProvider::Helpers::SearchTopK: bounded top-K selector and progress cursor
//!
//! ## Contract
//!
//! - `Struct<V>::WithCapacity(<Capacity>)`: keeps at most `Capacity` distinct
//!   `resource` keys in a `BBTreeMap`, i.e. the lexicographically smallest keys
//!   seen so far.
//! - `Offer(<Key>, <Value>, <Merge>)`: merges a duplicate key into the retained
//!   entry in completion order, admits a new key when there is room or when it
//!   sorts before the current largest key (evicting that largest entry), and
//!   otherwise drops the value. Once a key is evicted it can never re-enter the
//!   top-K because keys are only ever replaced by smaller ones.
//! - `TakeProgress()`: claims and returns (in key order) every retained value
//!   not yet emitted by a progress tick. Evicting an entry drops its claimed
//!   flag with it, so files evicted before they were claimed are never emitted,
//!   and `TakeProgress` never scans anything larger than the retained top-K.
//! - `IntoEntries()` / `IntoValues()`: consume the selector in ascending key
//!   order, which is the same order as the default full-collect stable
//!   `sort_by(resource)`.
//! - `PageCapacity(<Offset>, <MaxResults>)`: `Offset + MaxResults` with
//!   saturating arithmetic; `MaxResults == 0` needs no retained entries because
//!   the returned page is always empty.
//!
//! ## Limits
//!
//! - Progress is a bounded preview, not a complete list: a file emitted by an
//!   earlier tick can later be evicted from the top-K by a smaller `resource`
//!   and will then be absent from the final returned page. Files evicted before
//!   they are claimed are never emitted at all, including by the final flush.
//!   Callers reconcile progress against the final array.
//! - `TakeProgress` clones each newly claimed value once so serialization and
//!   event emission happen outside the collection lock.
//! - Only compiled with `ReactorSearch`.

/// Bounded selector retaining at most `Capacity` distinct `resource` keys.
pub(crate) struct HelpersSearchTopK<V> {
	/// Retained values keyed by resource, ordered lexicographically.
	Entries: BBTreeMap<String, Retained<V>>,

	/// Maximum number of retained entries (`offset + max_results`).
	Capacity: usize,
}

/// One retained value and whether a progress tick already claimed it.
struct Retained<V> {
	/// The retained value (file matches).
	Value: V,

	/// `true` once `TakeProgress` returned this value.
	Claimed: bool,
}

impl<V> HelpersSearchTopK<V> {
	/// Create an empty selector bounded to `Capacity` distinct keys.
	pub(crate) fn WithCapacity(Capacity: usize) -> Self {
		Self { Capacity, Entries: BBTreeMap::new() }
	}

	/// Number of entries currently retained.
	pub(crate) fn Len(&self) -> usize { self.Entries.len() }

	/// Configured maximum number of retained entries.
	pub(crate) fn Capacity(&self) -> usize { self.Capacity }

	/// Offer one key/value pair. A duplicate key is merged into the existing
	/// retained value via `Merge`; a new key is admitted when there is room or
	/// when it is lexicographically smaller than the current largest key
	/// (evicting that largest entry). Returns the evicted `(key, value)` when
	/// an eviction happened, `None` otherwise.
	pub(crate) fn Offer<F>(
		&mut self,

		Key: String,

		Value: V,

		Merge: F,
	) -> Option<(String, V)>
	where
		F: FnOnce(&mut V, V), {
		if let Some(Existing) = self.Entries.get_mut(&Key) {
			Merge(&mut Existing.Value, Value);

			return None;
		}

		if self.Capacity == 0 {
			return None;
		}

		if self.Entries.len() >= self.Capacity {
			let Some((LargestKey, _)) = self.Entries.last_key_value() else {
				return None;
			};

			if Key.as_str() >= LargestKey.as_str() {
				return None;
			}

			let Some((EvictedKey, Evicted)) = self.Entries.pop_last() else {
				return None;
			};

			self.Entries.insert(Key, Retained { Claimed: false, Value });

			return Some((EvictedKey, Evicted.Value));
		}

		self.Entries.insert(Key, Retained { Claimed: false, Value });

		None
	}

	/// Claim and return every retained value not yet emitted, in ascending
	/// key order. The returned values are clones; the selector keeps the
	/// originals for the final page.
	pub(crate) fn TakeProgress(&mut self) -> Vec<V>
	where
		V: Clone, {
		let mut New = Vec::new();

		for Entry in self.Entries.values_mut() {
			if !Entry.Claimed {
				Entry.Claimed = true;

				New.push(Entry.Value.clone());
			}
		}

		New
	}

	/// Consume the selector into `(key, value)` pairs in ascending key order.
	pub(crate) fn IntoEntries(self) -> impl Iterator<Item = (String, V)> {
		self.Entries.into_iter().map(|(Key, Entry)| (Key, Entry.Value))
	}

	/// Consume the selector into values in ascending key order.
	pub(crate) fn IntoValues(self) -> impl Iterator<Item = V> {
		self.IntoEntries().map(|(_, Value)| Value)
	}
}

/// Maximum number of distinct file resources worth retaining for one page.
///
/// `max_results == 0` returns `0` because the final `take(0)` page is empty
/// regardless of `offset`; otherwise `offset + max_results` saturates at
/// `usize::MAX` so an overflowing request keeps everything it saw (matching
/// the default full-collect path's final `skip(offset).take(max_results)`).
pub(crate) fn PageCapacity(Offset: usize, MaxResults: usize) -> usize {
	if MaxResults == 0 { 0 } else { Offset.saturating_add(MaxResults) }
}

#[cfg(test)]
mod Test;

use bbtree::unsync::BBTreeMap;
