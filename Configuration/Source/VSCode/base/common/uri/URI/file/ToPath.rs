//! # LibraryMountain::VSCode::base::common::uri::URI::file::ToPath: `file://` URI to native path
//!
//! ## Contract
//!
//! - `Fn(Text) -> PathBuf`: converts a `file://` URI string to a native path
//!   through `url::Url::to_file_path` (percent escapes and the Windows
//!   `/C:/...` drive form decoded), and on Windows converts a bare URI path
//!   (`/C:/...`, `//server/share`) to its native form; other values pass
//!   through verbatim.
//! - On Windows the drive letter of the result is lowercased, matching VS
//!   Code's `uriToFsPath(uri, false)` (`uri.ts:643-668`): `file:///C:/win/path`
//!   and the bare URI path `/C:/win/path` both yield `c:\win\path`.

/// Converts a `file://` URI string (or a bare path) to a native path.
///
/// `url::Url::to_file_path` decodes percent escapes and turns the URI drive
/// form `/C:/...` into `C:\...` on Windows; the drive letter is then lowercased
/// like VS Code's `fsPath`. Text without a `file://` scheme is already a path
/// and is returned verbatim, except a bare `/C:/...` URI path which is handled
/// by `DriveForm::Fn`; a `file://` string that does not parse loses only its
/// literal prefix.
pub fn Fn(Text:&str) -> std::path::PathBuf {
	if Text.starts_with("file://") {
		if let Ok(URL) = url::Url::parse(Text) {
			if let Ok(Path) = URL.to_file_path() {
				return LowerDriveLetter(Path);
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

/// Lowercases a Windows drive letter (`C:\...` -> `c:\...`) like
/// `uriToFsPath`; leaves non-drive paths (UNC, relative) unchanged.
fn LowerDriveLetter(Path:std::path::PathBuf) -> std::path::PathBuf {
	#[cfg(windows)]
	{
		let Text = Path.to_string_lossy();

		let Bytes = Text.as_bytes();

		if Bytes.len() >= 2
			&& Bytes[0].is_ascii_alphabetic()
			&& Bytes[1] == b':'
		{
			let mut Lowered = String::with_capacity(Text.len());

			Lowered.push((Bytes[0] as char).to_ascii_lowercase());

			Lowered.push_str(&Text[1..]);

			return std::path::PathBuf::from(Lowered);
		}

		return Path;
	}

	#[cfg(not(windows))]
	{
		Path
	}
}
