//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::SweepStaleSiblings: stale staging/backup cleanup
//!
//! ## Contract
//!
//! - `Fn(InstallRoot, Base, MaxAge)`: removes hidden sibling directories (or
//!   files) under `InstallRoot` named `.{Base}.backup-*` or `.{Base}.staging-*`
//!   whose modification time is at least `MaxAge` old. Removal failures are
//!   logged and never fail the caller.
//!
//! ## Limits
//!
//! - Only entries carrying the exact `.{Base}.backup-` / `.{Base}.staging-`
//!   prefix are considered; active installs, other extensions and ordinary
//!   files are untouched.
//! - Entries younger than `MaxAge` are left alone so a concurrent install in
//!   another process can still roll back from its backup. A missing/unreadable
//!   root, entry metadata or modification time is skipped silently.

/// Removes stale hidden staging/backup siblings left by interrupted installs.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	InstallRoot: &Path,

	Base: &str,

	MaxAge: Duration,
) {
	let Ok(Entries) = fs::read_dir(InstallRoot) else {
		return;
	};

	let BackupPrefix = format!(".{}.backup-", Base);

	let StagingPrefix = format!(".{}.staging-", Base);

	for Entry in Entries.flatten() {
		let Name = Entry.file_name();

		let Some(Name) = Name.to_str() else {
			continue;
		};

		if !Name.starts_with(&BackupPrefix) && !Name.starts_with(&StagingPrefix)
		{
			continue;
		}

		let Ok(Metadata) = Entry.metadata() else {
			continue;
		};

		let Ok(Modified) = Metadata.modified() else {
			continue;
		};

		let Ok(Age) = Hosted::Time::System_Clock::System_Clock::System_Time_Now()
			.duration_since(Modified)
		else {
			continue;
		};

		if Age < MaxAge {
			continue;
		}

		let Path = Entry.path();

		if let Err(Error) = if Metadata.is_dir() {
			fs::remove_dir_all(&Path)
		} else {
			fs::remove_file(&Path)
		} {
			dev_log!(
				"extensions",
				"warn: [VSIXInstaller] could not remove stale sibling {}: {}",
				Path.display(),
				Error
			);
		}
	}
}

use std::{
	fs,
	path::Path,
	time::{Duration, SystemTime},
};

use crate::dev_log;
