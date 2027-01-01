//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::AbsoluteOSPath: restore the leading separator
//!
//! ## Contract
//!
//! - `Fn(<CleanPath>) -> String`: returns a Windows drive path unchanged and
//!   prepends `/` to a POSIX path.
//!
//! ## Limits
//!
//! - Pure string transform; no filesystem access.

/// Restores the leading separator stripped from a POSIX absolute path; a
/// Windows drive path is already absolute and is returned unchanged.
pub(super) fn Fn(CleanPath:&str) -> String {

	#[cfg(windows)]
	{
		let Bytes = CleanPath.as_bytes();

		if Bytes.len() >= 3
			&& Bytes[0].is_ascii_alphabetic()

			&& Bytes[1] == b':'
			&& matches!(Bytes[2], b'/' | b'\\')

		{
			return CleanPath.to_string();
		}
	}

	format!("/{}", CleanPath)
}
