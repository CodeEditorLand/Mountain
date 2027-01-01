//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::Cache: the static-asset cache cell
//!
//! ## Contract
//!
//! - `Static`: process-wide `RwLock<Option<BBTreeMap<String, CacheEntry>>>`;
//!   `None` until `InitCache::Fn` runs.
//!
//! ## Limits
//!
//! - In-memory only; cleared on process exit.

/// Simple in-memory cache for static assets
///
/// Uses a BBTreeMap to store cached responses by URL path with a TTL and a
/// maximum entry count; entries older than `CacheTTL` are ignored and removed,
/// and the oldest entry is evicted when the cache is full.
pub(super) static Static: RwLock<Option<BBTreeMap<String, CacheEntry>>> =
	RwLock::new(None);

use std::sync::RwLock;

use bbtree::unsync::BBTreeMap;

use super::CacheEntry::CacheCacheEntry as CacheEntry;
