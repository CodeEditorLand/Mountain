//! # LibraryMountain::VSCode::base::common::uri::URI::file::DriveForm: Windows URI drive-form conversion
//!
//! ## Contract
//!
//! - `Fn(Text) -> Option<String>`: on Windows, when `Text` is the URI drive
//!   form `/C:/...`, returns the native `C:\...` spelling; otherwise `None`.

/// Converts a Windows URI drive-form path to its native spelling.
pub(crate) fn Fn(Text:&str) -> Option<String> {

	#[cfg(windows)]
	{
		let Bytes = Text.as_bytes();

		if Bytes.len() >= 3
			&& Bytes[0] == b'/'
			&& Bytes[1].is_ascii_alphabetic()

			&& Bytes[2] == b':'
		{
			return Some(Text[1..].replace('/', "\\"));
		}
	}

	let _ = Text;

	None
}
