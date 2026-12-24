//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::Dev_Active: live dev session predicate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when `LandDevURL` is set and non-empty.
//!
//! ## Limits
//!
//! - Reads the route URL each call; no caching.

/// True when `LandDevURL` is set and non-empty (live dev session). In that
/// mode the `ApplicationRoot` fallback reads `Static/Application/` files fresh
/// and sends `Cache-Control: no-store` instead of the immutable policy below.
pub(super) fn Fn() -> bool { !crate::Route::Url::Dev_URL::Fn().is_empty() }
