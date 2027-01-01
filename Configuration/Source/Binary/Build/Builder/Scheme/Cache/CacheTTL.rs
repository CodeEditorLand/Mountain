//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::CacheTTL: cache entry lifetime
//!
//! ## Contract
//!
//! - `Const`: how long a cached static-asset response stays valid (300
//!   seconds).
//!
//! ## Limits
//!
//! - Fixed at compile time.

/// How long a cached static-asset response stays valid.
pub(super) const Const: Duration = Duration::from_secs(300);

use std::time::Duration;
