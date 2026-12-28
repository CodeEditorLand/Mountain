//! # LibraryMountain::Binary::Build::Builder::Scheme::MIMEFromExtension: extension MIME lookup
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> &'static str`: maps the path's final extension through the
//!   generated `MIME_ROWS` table (`Maintain.AssetTables`, a typed projection of
//!   `Hosted::MIME::FromExtension::ROWS`) and returns its bare media type (no
//!   charset parameter).
//! - Refuses an unrecognised extension by returning `application/octet-stream`.
//! - The extension table is the generated projection of `Hosted::MIME`; the
//!   scheme handler owns only the lookup and the octet-stream fallback.
//!
//! ## Limits
//!
//! - Matching is ASCII case-insensitive over the final extension; the bare view
//!   drops `; charset=utf-8` that the shared table carries for textual formats.
//! - Does not inspect file contents or strip query strings.

/// Returns the bare MIME type for a file path by suffix.
pub(crate) fn Fn(Path:&str) -> &'static str {

	crate::Binary::Build::Builder::Scheme::Handlers::AssetTable::MIME_For_Path(
		Path,
	)
	.map(|Row| Row.Bare)
	.unwrap_or("application/octet-stream")
}
