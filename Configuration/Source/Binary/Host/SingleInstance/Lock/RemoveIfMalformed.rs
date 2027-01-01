//! # LibraryMountain::Binary::Host::SingleInstance::Lock::RemoveIfMalformed: remove a malformed lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>)`: removes `LockPath` only when `Read::Fn` reports
//!   `ReadFailure::LockReadFailure::Malformed`.
//!
//! ## Limits
//!
//! - Removal errors are ignored; a missing file is left alone.

/// Removes `LockPath` only when it is still malformed.
pub fn Fn(LockPath:&FSPath) {

	if matches!(Read::Fn(LockPath), Err(ReadFailure::Malformed)) {
		let _ = std::fs::remove_file(LockPath);
	}
}

use std::path::Path as FSPath;

use super::{Read, ReadFailure::LockReadFailure as ReadFailure};
