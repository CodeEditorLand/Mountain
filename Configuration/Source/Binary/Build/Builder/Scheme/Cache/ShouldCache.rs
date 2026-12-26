//! # LibraryMountain::Binary::Build::Builder::Scheme::Cache::ShouldCache: cacheable asset predicate
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> bool`: true for CSS, JS, images, fonts and other static
//!   assets by lowercase suffix.
//!
//! ## Limits
//!
//! - Static suffix table only.

/// Check if a path should be cached
///
/// Returns true for CSS, JS, images, fonts, and other static assets.
pub(crate) fn Fn(path:&str) -> bool {

	let path_lower = path.to_lowercase();

	path_lower.ends_with(".css")

		|| path_lower.ends_with(".js")

		|| path_lower.ends_with(".png")

		|| path_lower.ends_with(".jpg")

		|| path_lower.ends_with(".jpeg")

		|| path_lower.ends_with(".gif")

		|| path_lower.ends_with(".svg")

		|| path_lower.ends_with(".woff")

		|| path_lower.ends_with(".woff2")

		|| path_lower.ends_with(".ttf")

		|| path_lower.ends_with(".eot")

		|| path_lower.ends_with(".ico")
}
