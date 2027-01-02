//! # LibraryMountain::VSCode::base::common::uri::URI::file::DriveForm: Windows URI drive-form conversion
//!
//! ## Contract
//!
//! - `Fn(Text) -> Option<String>`: on Windows, when `Text` is the URI drive
//!   form `/C:/...`, returns the native `c:\...` spelling with the drive letter
//!   lowercased, matching VS Code's `uriToFsPath` (`uri.ts:649-667`); otherwise
//!   `None`.
//! - Delegates the drive lowercasing and `/` -> `\` separator conversion to
//!   `Hosted::URL::FS_Path::Fn("file", "", Text)` so one owner implements the
//!   VS Code drive/case/separator rules.

/// Converts a Windows URI drive-form path to its native spelling.
pub(crate) fn Fn(Text: &str) -> Option<String> {
	#[cfg(windows)]
	{
		if Spatial::Path::Drive_End::Fn(Text).is_some() {
			return Some(Hosted::URL::FS_Path::Fn("file", "", Text));
		}
	}

	let _ = Text;

	None
}
