//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Install::Remove_Path: Remove_Path

/// Removes a staging or backup sibling whether it is a directory or a regular
/// file.
///
/// A corrupt install slot can be a plain file instead of a directory (the
/// backup of a previous failed install then is a file too), so backup cleanup
/// must not assume `remove_dir_all` applies. Best effort: a missing path is a
/// no-op and a removal failure is logged, never propagated to the caller.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(Path:&Path) {
	if !Path.exists() {
		return;
	}

	let Result = if Path.is_dir() {
		fs::remove_dir_all(Path)
	} else {
		fs::remove_file(Path)
	};

	if let Err(Error) = Result {
		dev_log!(
			"extensions",
			"warn: [VSIXInstaller] could not remove {}: {}",
			Path.display(),
			Error
		);
	}
}

use std::{fs, path::Path};

use crate::dev_log;
