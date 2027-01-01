//! # LibraryMountain::Binary::Host::SingleInstance::Lock::ReadFailure: read failure kind
//!
//! ## Contract
//!
//! - `LockReadFailure`: `Missing` when no lockfile exists at the path, `Malformed` when
//!   the file exists but is not a valid record.
//!
//! ## Limits
//!
//! - Distinguishes only those two cases.

/// Why the lockfile could not be read as a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockReadFailure {

	/// No lockfile exists at the path.
	Missing,

	/// The lockfile exists but is not a valid record.
	Malformed,
}
