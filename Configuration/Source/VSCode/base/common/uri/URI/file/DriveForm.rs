//! # LibraryMountain::VSCode::base::common::uri::URI::file::DriveForm: Windows URI drive-form conversion
//!
//! ## Contract
//!
//! - `Fn(Text) -> Option<String>`: on Windows, when `Text` is the URI drive
//!   form `/C:/...`, returns the native `c:\...` spelling with the drive letter
//!   lowercased, matching VS Code's `uriToFsPath` (`uri.ts:649-667`); otherwise
//!   `None`.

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
			let mut Native = String::with_capacity(Text.len() - 1);

			Native.push((Bytes[1] as char).to_ascii_lowercase());

			Native.push_str(&Text[2..].replace('/', "\\"));

			return Some(Native);
		}
	}

	let _ = Text;

	None
}
