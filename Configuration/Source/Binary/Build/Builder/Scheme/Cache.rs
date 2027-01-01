//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache: static-asset response cache
//!
//! ## Contract
//!
//! - `CacheEntry::CacheCacheEntry`: cached response bytes, content type, cache control,
//!   optional ETag and Last-Modified, and the wall-clock store time in epoch
//!   milliseconds.
//! - `Cache::Static`: process-wide `RwLock<Option<BBTreeMap<String,
//!   CacheEntry>>>`.
//! - `MaxCacheEntries::Const` caps the entry count at 256; `CacheTTL::Const`
//!   expires entries after 300 seconds.
//! - `InitCache::Fn`, `GetCached::Fn`, `SetCached::Fn` and `ShouldCache::Fn`
//!   initialize, read, store and classify static assets; a hit past its TTL is
//!   removed and refetched, and the oldest entry is evicted when full.
//!
//! ## Limits
//!
//! - In-memory only; cleared on process exit.
//! - `ShouldCache::Fn` reads the generated `Cacheable` flags from
//!   `Generated_Asset_Tables::MIME_ROWS` (`Maintain.AssetTables`).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// One cached static-asset response.
#[path = "Cache/CacheEntry.rs"]
pub mod CacheEntry;

/// The process-wide static-asset cache.
#[path = "Cache/Cache.rs"]
pub mod Cache;

/// Maximum number of cached responses.
#[path = "Cache/MaxCacheEntries.rs"]
pub mod MaxCacheEntries;

/// Time-to-live for a cached response.
#[path = "Cache/CacheTTL.rs"]
pub mod CacheTTL;

/// Initialize the cache on first use.
#[path = "Cache/InitCache.rs"]
pub mod InitCache;

/// Read a cached response, expiring entries past their TTL.
#[path = "Cache/GetCached.rs"]
pub mod GetCached;

/// Store a response, evicting the oldest entry when full.
#[path = "Cache/SetCached.rs"]
pub mod SetCached;

/// Classify a path as a cacheable static asset.
#[path = "Cache/ShouldCache.rs"]
pub mod ShouldCache;
