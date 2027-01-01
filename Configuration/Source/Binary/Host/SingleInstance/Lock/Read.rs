//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Read: read the lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>) -> Result<Record::LockRecordRow,
//!   ReadFailure::LockReadFailure>`: reads and parses the JSON record;
//!   `NotFound` maps to `Missing`, any other read error or parse failure maps
//!   to `Malformed`.
//!
//! ## Limits
//!
//! - Does not retry or distinguish other IO errors.

/// Reads and parses the lockfile record.
pub fn Fn(LockPath: &FSPath) -> Result<Record, ReadFailure> {
	let Bytes = std::fs::read(LockPath).map_err(|Error| {
		match Error.kind() {
			std::io::ErrorKind::NotFound => ReadFailure::Missing,

			_ => ReadFailure::Malformed,
		}
	})?;

	let Text =
		std::str::from_utf8(&Bytes).map_err(|_| ReadFailure::Malformed)?;

	let Limit = Hosted::Boundary::Limit::Default();

	let Value = Hosted::Boundary::Decode::Fn(Text, &Limit)
		.map_err(|_| ReadFailure::Malformed)?;

	<Record as serde::Deserialize>::deserialize(Value)
		.map_err(|_| ReadFailure::Malformed)
}

use std::path::Path as FSPath;

use super::{
	ReadFailure::LockReadFailure as ReadFailure,
	Record::LockRecordRow as Record,
};
