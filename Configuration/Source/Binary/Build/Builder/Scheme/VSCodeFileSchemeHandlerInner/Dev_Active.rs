//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::Dev_Active: live dev session predicate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when `LandDevURL` (or the Tauri `build.devUrl`
//!   fallback) is set and non-empty; resolved once per process and cached.
//!
//! ## Limits
//!
//! - Cached in a `OnceLock`: `LandDevURL` and the fallback are startup-time
//!   process configuration, so later environment changes are not observed.

/// True when `LandDevURL` is set and non-empty (live dev session). In that
/// mode the `ApplicationRoot` fallback reads `Static/Application/` files fresh
/// and sends `Cache-Control: no-store` instead of the immutable policy below.
///
/// Resolved once: the route URL is startup configuration and the asset
/// resolvers ask this on every embedded request to decide whether the
/// decompressed-asset cache may be used.
pub(crate) fn Fn() -> bool {

	static ACTIVE:std::sync::OnceLock<bool> = std::sync::OnceLock::new();

	*ACTIVE.get_or_init(|| !crate::Route::URL::Dev_URL::Fn().is_empty())
}
