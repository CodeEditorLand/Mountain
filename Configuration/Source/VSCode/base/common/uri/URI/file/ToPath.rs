//! # LibraryMountain::VSCode::base::common::uri::URI::file::ToPath: `file://` URI to native path
//!
//! ## Contract
//!
//! - `Fn(Text) -> PathBuf`: converts a `file://` URI string to its native
//!   filesystem path with VS Code's own pipeline: `URI.parse(Text)` followed
//!   by `fsPath::Fn` (`uri.ts:271-284`, `643-668`). Percent escapes are
//!   decoded once, `..`/`.` path segments are preserved (not normalized), a
//!   UNC authority becomes `//server/share` (native `\\server\share` on
//!   Windows) and a drive-letter path has its drive letter lowercased on every
//!   platform (`file:///C:/win/path` -> `c:/win/path`, `c:\win\path` on
//!   Windows).
//! - On Windows a bare URI path (`/C:/...`, `//server/share`) is also converted
//!   to its native form; other text is returned verbatim.
//! - `Surface::Const`: `VSCode/base/common/uri/URI/file/ToPath`.
//!
//! ## Limits
//!
//! - Text without a `file://` prefix is treated as an already-decoded path or bare
//!   URI path; on non-Windows a bare `/C:/...` URI path is not rewritten (only `file://`
//!   strings and `fsPath::Fn` apply the drive rules there).
//! - Does not check that the path exists.

/// Converts a `file://` URI string (or a bare path) to a native path.
pub fn Fn(Text: &str) -> std::path::PathBuf {
	if Text.starts_with("file://") {
		return std::path::PathBuf::from(
			crate::VSCode::base::common::uri::URI::fsPath::Fn(
				&crate::VSCode::base::common::uri::URI::parse::Fn(Text),
			),
		);
	}

	// A VS Code URI `path` is `/C:/...` for a Windows drive and
	// `//server/share` for a UNC path; neither is a valid native path.
	#[cfg(windows)]
	{
		if let Some(Native) = super::DriveForm::Fn(Text) {
			return std::path::PathBuf::from(Native);
		}

		if Text.starts_with("//") {
			return std::path::PathBuf::from(
				Spatial::Path::Native::Fn(Text).into_owned(),
			);
		}
	}

	std::path::PathBuf::from(Text)
}
