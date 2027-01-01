//! # LibraryMountain::Binary::Host::SingleInstance::Lock::ReleaseOwned: token-checked release
//!
//! ## Contract
//!
//! - `Fn(<LockPath>, <Token>)`: removes `LockPath` only when its record's
//!   `token` equals `Token`.
//!
//! ## Limits
//!
//! - Removal errors are ignored; a malformed record is left alone.

/// Removes the lockfile if it is still the one this process published.
pub fn Fn(LockPath: &FSPath, Token: &str) {
	match Read::Fn(LockPath) {
		Ok(Current) if Current.token == Token => {
			let _ = std::fs::remove_file(LockPath);
		},

		_ => {},
	}
}

use std::path::Path as FSPath;

use super::super::IO::Read;
