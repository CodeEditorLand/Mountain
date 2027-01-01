//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::CacheControlFor: cache policy
//!
//! ## Contract
//!
//! - `Fn(<CleanPath>) -> &'static str`: always returns `no-store`.
//!
//! ## Limits
//!
//! - Ignores the path; no caching policy variation.

/// Cache-Control policy for a resolved path: `no-store` for every response.
/// The WebView must never serve a cached module/product.json from an earlier
/// session or earlier dev edit; the handler's own in-process asset map already
/// avoids re-reading embedded bytes on every request, and the dev path reads
/// files fresh from disk.
pub(super) fn Fn(_CleanPath: &str) -> &'static str { "no-store" }
