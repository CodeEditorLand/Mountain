//! # LibraryMountain::Binary::Build::Builder::Scheme::Response::GetCORSOrigins: scheme origin list
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: combined custom-scheme origins for macOS, Linux
//!   and Windows (`land://localhost`, `http://land.localhost`,
//!   `land://code.editor.land`).
//!
//! ## Limits
//!
//! - Static literal; not configurable.

/// Returns the combined list of custom-scheme origins for macOS, Linux and
/// Windows.
pub(super) fn Fn() -> &'static str {

	// Support both macOS/Linux (land://localhost) and Windows (http://land.localhost)
	"land://localhost, http://land.localhost, land://code.editor.land"
}
