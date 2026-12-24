//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache: static-asset response cache
//!
//! ## Contract
//!
//! - `CacheEntry::Struct`: cached response bytes, content type, cache control,
//!   optional ETag and Last-Modified, and the store instant.
//! - `Cache::Static`: process-wide `RwLock<Option<HashMap<String, CacheEntry>>>`.
//! - `MaxCacheEntries::Const` caps the entry count at 256; `CacheTTL::Const`
//!   expires entries after 300 seconds.
//! - `InitCache::Fn`, `GetCached::Fn`, `SetCached::Fn` and `ShouldCache::Fn`
//!   initialize, read, store and classify static assets; a hit past its TTL is
//!   removed and refetched, and the oldest entry is evicted when full.
//!
//! ## Limits
//!
//! - In-memory only; cleared on process exit.
//! - `ShouldCache::Fn` matches a fixed list of static-asset extensions.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// One cached static-asset response.
pub mod CacheEntry;

/// The process-wide static-asset cache.
pub mod Cache;

/// Maximum number of cached responses.
pub mod MaxCacheEntries;

/// Time-to-live for a cached response.
pub mod CacheTTL;

/// Initialize the cache on first use.
pub mod InitCache;

/// Read a cached response, expiring entries past their TTL.
pub mod GetCached;

/// Store a response, evicting the oldest entry when full.
pub mod SetCached;

/// Classify a path as a cacheable static asset.
pub mod ShouldCache;
