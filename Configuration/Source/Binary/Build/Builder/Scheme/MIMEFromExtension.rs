//! # LibraryMountain::Binary::Build::Builder::Scheme::MIMEFromExtension: extension MIME lookup
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> &'static str`: maps the path's final extension through
//!   `Hosted::MIME::FromPath` and returns the bare media type (no charset
//!   parameter) via `Hosted::MIME::Bare`.
//! - Refuses an unrecognised extension by returning `application/octet-stream`.
//! - The extension table is `Hosted::MIME`; the scheme handler owns only the
//!   bare-type view and the octet-stream fallback.
//!
//! ## Limits
//!
//! - Matching is ASCII case-insensitive over the final extension; the bare view
//!   drops `; charset=utf-8` that the shared table carries for textual formats.
//! - Does not inspect file contents or strip query strings.

/// Returns the bare MIME type for a file path by suffix.
pub(crate) fn Fn(Path:&str) -> &'static str {
	Hosted::MIME::Bare::Fn(
		Hosted::MIME::FromPath::Fn(std::path::Path::new(Path))
			.unwrap_or("application/octet-stream"),
	)
}
