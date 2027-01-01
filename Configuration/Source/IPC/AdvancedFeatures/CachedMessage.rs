//! # LibraryMountain::IPC::AdvancedFeatures::CachedMessage: TTL cache entry
//!
//! ## Contract
//!
//! - `AdvancedFeaturesCachedMessage`: one TTL-bound cache entry holding the
//!   JSON `data` payload, the UNIX-second `timestamp` it was stored at and its
//!   `ttl` in seconds.
//!
//! ## Limits
//!
//! - The entry does not enforce expiry itself; the cache reader and
//!   `Features::CleanupCache` own that decision.

/// One TTL-bound cache entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedFeaturesCachedMessage {
	/// The cached JSON payload.
	pub data: serde_json::Value,

	/// UNIX timestamp, in seconds, at which the entry was stored.
	pub timestamp: u64,

	/// Time to live, in seconds, counted from `timestamp`.
	pub ttl: u64,
}

use serde::{Deserialize, Serialize};
