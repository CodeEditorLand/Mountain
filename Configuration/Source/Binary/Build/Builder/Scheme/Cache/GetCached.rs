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

	let expired = entries
		.get(path)
		.is_some_and(|entry| entry.cached_at.elapsed() > CacheTTL);

	if expired {
		entries.remove(path);

		return None;
	}

	entries.get(path).cloned()
}

use super::Cache::Static as Cache;
use super::CacheEntry::Struct as CacheEntry;
use super::CacheTTL::Const as CacheTTL;
