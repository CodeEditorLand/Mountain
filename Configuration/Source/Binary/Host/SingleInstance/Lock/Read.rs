//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Read: read the lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>) -> Result<Record::Struct, ReadFailure::Enum>`: reads and
//!   parses the JSON record; `NotFound` maps to `Missing`, any other read error
//!   or parse failure maps to `Malformed`.
//!
//! ## Limits
//!
//! - Does not retry or distinguish other IO errors.

/// Reads and parses the lockfile record.
pub fn Fn(LockPath:&FSPath) -> Result<Record, ReadFailure> {

	serde_json::from_slice::<Record>(&std::fs::read(LockPath).map_err(
		|Error| {
			match Error.kind() {
				std::io::ErrorKind::NotFound => ReadFailure::Missing,

				_ => ReadFailure::Malformed,
			}
		},
	)?)
	.map_err(|_| ReadFailure::Malformed)
}

use std::path::Path as FSPath;

use super::{ReadFailure::Enum as ReadFailure, Record::Struct as Record};
