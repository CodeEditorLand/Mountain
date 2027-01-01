//! # LibraryMountain::Binary::Build::Builder::Scheme::AssetTable: generated asset-table lookups
//!
//! ## Contract
//!
//! - `MIME_For_Path(<Path>) -> Option<&'static MIMERow>`: the generated
//!   `MIME_ROWS` row for the path's final extension (ASCII case-insensitive),
//!   using the same `std::path::Path::extension` semantics as
//!   `Hosted::MIME::FromPath`.
//! - `Is_Cacheable_Path(<Path>) -> bool`: whether any generated row flagged
//!   `Cacheable` matches the path's `.ext` suffix (ASCII case-insensitive).
//! - `Is_Asset_Request_Path(<Path>) -> bool`: whether any generated row flagged
//!   `AssetRequest` matches the path's `.ext` suffix.
//! - Reads only the compile-time `Generated_Asset_Tables::MIME_ROWS` table
//!   (`Maintain.AssetTables`); no filesystem or manifest access.
//!
//! ## Limits
//!
//! - Path text only: no content sniffing, no query stripping. Suffix checks
//!   mirror the former `ends_with(".ext")` predicates on the lowercased path.
//! - Unknown extensions resolve to `None`; each caller keeps its own fallback.

/// The generated row for a path's final extension.
pub(crate) fn MIME_For_Path(
	Path: &str,
) -> Option<&'static crate::Generated_Asset_Tables::MIMERow> {
	let Extension = std::path::Path::new(Path).extension()?.to_str()?;

	crate::Generated_Asset_Tables::MIME_ROWS
		.iter()
		.find(|Row| Row.Extension.eq_ignore_ascii_case(Extension))
}

/// Whether `Lower` ends with `.<Extension>`.
fn Has_Suffix(Lower: &str, Extension: &str) -> bool {
	Lower.strip_suffix(Extension).is_some_and(|Head| Head.ends_with('.'))
}

/// Whether the `land://` static-asset cache may retain a response for `Path`.
pub(crate) fn Is_Cacheable_Path(Path: &str) -> bool {
	let Lower = Path.to_ascii_lowercase();

	crate::Generated_Asset_Tables::MIME_ROWS
		.iter()
		.any(|Row| Row.Cacheable && Has_Suffix(&Lower, Row.Extension))
}

/// Whether `Path` names an asset request whose HTML error page is replaced
/// with an empty `text/plain` miss.
pub(crate) fn Is_Asset_Request_Path(Path: &str) -> bool {
	let Lower = Path.to_ascii_lowercase();

	crate::Generated_Asset_Tables::MIME_ROWS
		.iter()
		.any(|Row| Row.AssetRequest && Has_Suffix(&Lower, Row.Extension))
}
