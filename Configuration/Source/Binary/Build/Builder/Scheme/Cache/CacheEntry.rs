//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::CacheEntry: one cached response
//!
//! ## Contract
//!
//! - `CacheCacheEntry`: cached response bytes with content type, cache control,
//!   optional ETag and Last-Modified, and the store instant used for TTL expiry
//!   and oldest-entry eviction.
//!
//! ## Limits
//!
//! - Stores cloned bytes; no compression or streaming.

/// Cache entry for static asset caching
#[derive(Clone)]
pub(crate) struct CacheCacheEntry {
	/// Cached response bytes
	pub(crate) body: Vec<u8>,

	/// Content-Type header value
	pub(crate) content_type: String,

	/// Cache-Control header value
	pub(crate) cache_control: String,

	/// ETag for conditional requests
	pub(crate) etag: Option<String>,

	/// Last-Modified timestamp
	pub(crate) last_modified: Option<String>,

	/// Wall-clock epoch milliseconds when this entry was stored, used for TTL
	/// expiry and oldest-entry eviction.
	pub(crate) cached_at: u64,
}
