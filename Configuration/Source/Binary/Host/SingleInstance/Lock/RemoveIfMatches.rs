//! # LibraryMountain::Binary::Host::SingleInstance::Lock::RemoveIfMatches: remove a stale lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>, <Expected>)`: removes `LockPath` only when its record's
//!   `pid`, `port` and `token` all equal `Expected`; a malformed record is left
//!   for `Startup::Claim::Fn`'s retry/removal path.
//!
//! ## Limits
//!
//! - Removal errors are ignored.

use std::path::Path as FsPath;

use super::Read;
use super::Record::Struct as Record;

/// Removes `LockPath` only when it still holds `Expected`; a malformed record
/// is left for `Startup::Claim::Fn`'s retry/removal path so a concurrent fallback
/// publish is never deleted here.
pub fn Fn(LockPath:&FsPath, Expected:&Record) {
	match Read::Fn(LockPath) {
		Ok(Current)
			if Current.pid == Expected.pid
				&& Current.port == Expected.port
				&& Current.token == Expected.token =>
		{
			let _ = std::fs::remove_file(LockPath);
		},

		_ => {},
	}
}
