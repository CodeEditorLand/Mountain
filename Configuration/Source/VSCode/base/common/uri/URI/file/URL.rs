//! # LibraryMountain::VSCode::base::common::uri::URI::file::URL: `file://` URL rendering
//!
//! ## Contract
//!
//! - `Fn(Path) -> String`: renders a filesystem path as a canonical `file://` URL
//!   string through `url::Url::from_file_path`, so a Windows drive path becomes
//!   `file:///C:/...`; a path that cannot be represented as an absolute file URL
//!   keeps the literal `file://` prefix.

/// Builds a canonical `file://` URL string for a filesystem path.
///
/// `URL::from_file_path` turns a Windows drive path into `file:///C:/...`;
/// the literal `file://` + path spelling has no `/` after the authority on
/// Windows, so `parse::Fn` would read its path as empty. A path that cannot be
/// represented as an absolute file URL keeps the literal prefix.
pub fn Fn(Path:&std::path::Path) -> String {

	match url::Url::from_file_path(Path) {
		Ok(URL) => URL.to_string(),

		Err(()) => format!("file://{}", Path.to_string_lossy()),
	}
}
