//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::GetCached: read a cached response
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Option<CacheEntry>`: returns a cached response when present
//!   and not past `CacheTTL`; an expired entry is removed and `None` returned.
//!
//! ## Limits
//!
//! - Keyed only by path; a poisoned lock or unset cache returns `None`.

/// Get a cached response if available
pub(crate) fn Fn(path:&str) -> Option<CacheEntry> {

	let mut cache = Cache.write().ok()?;

	let entries = cache.as_mut()?;

	let expired = entries.get(path).is_some_and(|entry| {
		Hosted::Time::Now_Millis::Fn().saturating_sub(entry.cached_at)

			> CacheTTL.as_millis() as u64
	});

	if expired {
		entries.remove(path);

		return None;
	}

	entries.get(path).cloned()
}

use super::{
	Cache::Static as Cache,
	CacheEntry::CacheCacheEntry as CacheEntry,
	CacheTTL::Const as CacheTTL,
};
