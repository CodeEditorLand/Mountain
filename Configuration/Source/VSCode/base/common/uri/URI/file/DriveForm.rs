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
		if Hosted::Path::Drive_End::Fn(Text).is_some() {
			let Stripped = Hosted::Path::Strip_Drive_Root::Fn(Text);

			let mut Native = String::with_capacity(Stripped.len());

			Native.push((Stripped.as_bytes()[0] as char).to_ascii_lowercase());

			let Tail = Hosted::Path::Native::Fn(&Stripped[1..]);

			Native.push_str(&Tail);

			return Some(Native);
		}
	}

	let _ = Text;

	None
}
