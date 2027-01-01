//! # LibraryMountain::Binary::Build::Builder::Scheme::VSCodeFileSchemeHandlerInner::IsAbsoluteOSPath: absolute path predicate
//!
//! ## Contract
//!
//! - `Fn(<CleanPath>) -> bool`: true when the path starts with a known POSIX
//!   root or, on Windows, carries a drive-letter prefix (`C:/` or `C:\`).
//!
//! ## Limits
//!
//! - Pure string predicate; no filesystem access.

/// True when `CleanPath` is a filesystem-absolute path with its leading
/// separator stripped: a known POSIX root, or on Windows a drive-letter path
/// (`C:/...` / `c:/...`).
pub(super) fn Fn(CleanPath:&str) -> bool {

	if PosixAbsoluteRoots.iter().any(|Prefix| CleanPath.starts_with(*Prefix)) {
		return true;
	}

	#[cfg(windows)]
	{
		let Bytes = CleanPath.as_bytes();

		return Bytes.len() >= 3
			&& Bytes[0].is_ascii_alphabetic()

			&& Bytes[1] == b':'
			&& matches!(Bytes[2], b'/' | b'\\');
	}

	#[cfg(not(windows))]
	{
		false
	}
}

use super::PosixAbsoluteRoots::Const as PosixAbsoluteRoots;
