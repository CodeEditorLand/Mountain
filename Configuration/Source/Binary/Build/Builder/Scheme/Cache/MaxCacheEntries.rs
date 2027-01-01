//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::MaxCacheEntries: cache capacity
//!
//! ## Contract
//!
//! - `Const`: maximum number of static-asset responses kept in the cache (256).
//!
//! ## Limits
//!
//! - Fixed at compile time.

/// Maximum number of static-asset responses kept in the cache.
pub(super) const Const: usize = 256;
