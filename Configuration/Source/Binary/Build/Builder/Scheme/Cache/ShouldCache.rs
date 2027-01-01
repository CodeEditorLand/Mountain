//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::ShouldCache: cacheable asset predicate
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> bool`: true when the generated `MIME_ROWS` table
//!   (`Maintain.AssetTables`) flags the path's extension `Cacheable` — CSS, JS,
//!   images and fonts by lowercase suffix.
//!
//! ## Limits
//!
//! - Compile-time suffix table only; the policy flags live with the asset-table
//!   derivation, not in this handler.

/// Check if a path should be cached
///
/// Returns true for CSS, JS, images, fonts, and other static assets.
pub(crate) fn Fn(path: &str) -> bool {
	crate::Binary::Build::Builder::Scheme::Handlers::AssetTable::Is_Cacheable_Path(path)
}
