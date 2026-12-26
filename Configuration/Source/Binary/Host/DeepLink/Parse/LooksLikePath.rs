//! # LibraryMountain::Binary::Host::DeepLink::Parse::LooksLikePath: path predicate
//!
//! ## Contract
//!
//! - `Fn(<Token>) -> bool`: true when the token exists, contains a separator,
//!   starts with `.` or `~`, has a drive prefix, or has an extension.
//!
//! ## Limits
//!
//! - Existence check touches the filesystem; no path validation beyond shape.

/// Whether `Token` looks like a filesystem path even when it does not exist
/// yet (contains a separator, starts with `.` / `~`, has a drive prefix or an
/// extension, or exists on disk).
pub(in super::super) fn Fn(Token:&str) -> bool {

	if Token.is_empty() {
		return false;
	}

	let Raw = Path::new(Token);

	if Raw.exists() {
		return true;
	}

	if Token.contains('/') || Token.contains('\\') {
		return true;
	}

	if Token.starts_with('.') || Token.starts_with('~') {
		return true;
	}

	let Bytes = Token.as_bytes();

	if Bytes.len() >= 2 && Bytes[0].is_ascii_alphabetic() && Bytes[1] == b':' {
		return true;
	}

	Raw.extension().is_some()
}

use std::path::Path;
