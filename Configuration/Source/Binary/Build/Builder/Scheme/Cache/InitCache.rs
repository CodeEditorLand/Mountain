//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::InitCache: initialize the cache
//!
//! ## Contract
//!
//! - `Fn()`: initializes the static-asset cache map on first use; a poisoned
//!   lock is ignored.
//!
//! ## Limits
//!
//! - Idempotent; never clears an existing cache.

/// Initialize the static asset cache
pub(crate) fn Fn() {

	let Ok(mut cache) = Cache.write() else {
		return;
	};

	if cache.is_none() {
		*cache = Some(BBTreeMap::new());
	}
}


use super::Cache::Static as Cache;

use bbtree::unsync::BBTreeMap;
