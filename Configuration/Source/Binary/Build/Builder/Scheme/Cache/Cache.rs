//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::Cache: the static-asset cache cell
//!
//! ## Contract
//!
//! - `Static`: process-wide `RwLock<Option<HashMap<String, CacheEntry>>>`; `None`
//!   until `InitCache::Fn` runs.
//!
//! ## Limits
//!
//! - In-memory only; cleared on process exit.

use std::{collections::HashMap, sync::RwLock};

use super::CacheEntry::Struct as CacheEntry;

/// Simple in-memory cache for static assets
///
/// Uses a HashMap to store cached responses by URL path with a TTL and a
/// maximum entry count; entries older than `CacheTTL` are ignored and removed,
/// and the oldest entry is evicted when the cache is full.
pub(super) static Static:RwLock<Option<HashMap<String, CacheEntry>>> =
	RwLock::new(None);
