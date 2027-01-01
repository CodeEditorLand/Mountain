//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::SetCached: store a cached response
//!
//! ## Contract
//!
//! - `Fn(<Path>, <CacheEntry>)`: stores a response; when the cache is full it
//!   first prunes expired entries and then evicts the oldest entry.
//!
//! ## Limits
//!
//! - Keyed only by path; a poisoned lock or unset cache is a no-op.

/// Store a response in the cache
pub(crate) fn Fn(path:&str, entry:CacheEntry) {

	let Ok(mut cache) = Cache.write() else {
		return;
	};

	match cache.as_mut() {
		Some(cache) => {
			if !cache.contains_key(path) && cache.len() >= MaxCacheEntries {
				let Now = Hosted::Time::Now_Millis::Fn();

				*cache = std::mem::take(cache)
					.into_iter()
					.filter(|(_, entry)| {
						Now.saturating_sub(entry.cached_at)

							<= CacheTTL.as_millis() as u64
					})
					.collect();

				if cache.len() >= MaxCacheEntries {
					if let Some(oldest) = cache
						.iter()
						.min_by_key(|(_, entry)| entry.cached_at)
						.map(|(key, _)| key.clone())

					{
						cache.remove(&oldest);
					}
				}
			}

			cache.insert(path.to_string(), entry);
		},

		None => {},
	}
}

use super::{
	Cache::Static as Cache,
	CacheEntry::CacheCacheEntry as CacheEntry,
	CacheTTL::Const as CacheTTL,
	MaxCacheEntries::Const as MaxCacheEntries,
};
