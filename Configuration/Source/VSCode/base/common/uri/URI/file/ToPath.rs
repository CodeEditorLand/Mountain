//! # LibraryMountain::VSCode::base::common::uri::URI::file::ToPath: `file://` URI to native path
//!
//! ## Contract
//!
//! - `Fn(Text) -> PathBuf`: converts a `file://` URI string to a native path
//!   through `url::Url::to_file_path` (percent escapes and the Windows
//!   `/C:/...` drive form decoded), and on Windows converts a bare URI path
//!   (`/C:/...`, `//server/share`) to its native form; other values pass
//!   through verbatim.

/// Converts a `file://` URI string (or a bare path) to a native path.
///
/// `url::Url::to_file_path` decodes percent escapes and turns the URI drive
/// form `/C:/...` into `C:\...` on Windows. Text without a `file://` scheme is
/// already a path and is returned verbatim; a `file://` string that does not
/// parse loses only its literal prefix.
pub fn Fn(Text:&str) -> std::path::PathBuf {

	if Text.starts_with("file://") {
		if let Ok(URL) = url::Url::parse(Text) {
			if let Ok(Path) = URL.to_file_path() {
				return Path;
			}
		}

		return std::path::PathBuf::from(Text.trim_start_matches("file://"));
	}

	// A VS Code URI `path` is `/C:/...` for a Windows drive and
	// `//server/share` for a UNC path; neither is a valid native path.
	#[cfg(windows)]
	{
		if let Some(Native) = super::DriveForm::Fn(Text) {
			return std::path::PathBuf::from(Native);
		}

		if Text.starts_with("//") {
			return std::path::PathBuf::from(Text.replace('/', "\\"));
		}
	}

	std::path::PathBuf::from(Text)
}
