//! # LibraryMountain::Binary::Host::SingleInstance::Lock::RemoveIfMalformed: remove a malformed lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>)`: removes `LockPath` only when `Read::Fn` reports
//!   `ReadFailure::Enum::Malformed`.
//!
//! ## Limits
//!
//! - Removal errors are ignored; a missing file is left alone.

use std::path::Path as FsPath;

use super::Read;
use super::ReadFailure::Enum as ReadFailure;

/// Removes `LockPath` only when it is still malformed.
pub fn Fn(LockPath:&FsPath) {
	if matches!(Read::Fn(LockPath), Err(ReadFailure::Malformed)) {
		let _ = std::fs::remove_file(LockPath);
	}
}
