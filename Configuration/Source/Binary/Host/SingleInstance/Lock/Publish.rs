//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Publish: publish the lockfile
//!
//! ## Contract
//!
//! - `Fn(<LockPath>, <Record>) -> Result<bool, String>`: writes a temp file and
//!   publishes it with a hard link (atomic, fails when the destination exists),
//!   falling back to an exclusive `create_new` write; `Ok(true)` when this
//!   process created the lockfile, `Ok(false)` when another instance owns it,
//!   `Err` on write failure.
//!
//! ## Limits
//!
//! - Removes the temp file on every path; does not fsync.

/// Publishes `Record` exclusively: `Ok(true)` when this process created the
/// lockfile, `Ok(false)` when another instance already owns it.
pub fn Fn(LockPath:&FSPath, Record:&Record) -> Result<bool, String> {

	let Content =
		serde_json::to_vec(Record).map_err(|Error| Error.to_string())?;

	let TempPath =
		LockPath.with_extension(format!("tmp.{}", std::process::id()));

	std::fs::write(&TempPath, &Content)
		.map_err(|Error| format!("write {}: {}", TempPath.display(), Error))?;

	// A hard link publishes the complete temp file under the lock name in one
	// atomic step and fails when the destination exists. Filesystems that do
	// not support hard links fall back to an exclusive create.
	let Published = match std::fs::hard_link(&TempPath, LockPath) {
		Ok(()) => Ok(true),

		Err(Error) if Error.kind() == std::io::ErrorKind::AlreadyExists => {
			Ok(false)
		},

		Err(_) => {
			match std::fs::OpenOptions::new()
				.write(true)
				.create_new(true)
				.open(LockPath)

			{
				Ok(mut File) => {
					match File.write_all(&Content) {
						Ok(()) => Ok(true),

						Err(Error) => Err(Error.to_string()),
					}
				},

				Err(Error)

					if Error.kind() == std::io::ErrorKind::AlreadyExists =>
				{
					Ok(false)
				},

				Err(Error) => Err(Error.to_string()),
			}
		},
	};

	let _ = std::fs::remove_file(&TempPath);

	Published
}

use std::{io::Write, path::Path as FSPath};

use super::Record::LockRecordRow as Record;
