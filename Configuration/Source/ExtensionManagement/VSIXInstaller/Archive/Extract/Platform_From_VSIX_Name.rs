//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Platform_From_VSIX_Name: Platform_From_VSIX_Name

/// The platform encoded in a VSIX file name: gallery cache
/// `<publisher>.<name>-<version>@<platform>.vsix` or VS Code's download
/// `<publisher>.<name>-<version>-<platform>.vsix`.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(VSIXPath:&Path) -> Option<String> {
	let Stem = VSIXPath.file_stem()?.to_str()?;

	if let Some((_, Platform)) = Stem.rsplit_once('@') {
		if let Some(Platform) = Normalise_Platform::Fn(Platform) {
			return Some(Platform);
		}
	}

	// VS Code's own download naming uses `-<platform>.vsix`
	// (`publisher.name-1.2.3-win32-x64.vsix`); try every dash suffix that
	// looks like a concrete platform.
	for (Index, _) in Stem.match_indices('-') {
		let Candidate = Stem.get(Index + 1..)?;

		let Platform = match Normalise_Platform::Fn(Candidate) {
			Some(Platform) => Platform,

			None => continue,
		};

		if ["win32-", "linux-", "darwin-", "alpine-", "freebsd-", "web"]
			.iter()
			.any(|Prefix| Platform.starts_with(Prefix))
		{
			return Some(Platform);
		}
	}

	None
}

// --- Internals ----------------------------------------------------------

use std::{
	fs::{self, File},
	io::{self, Read},
	path::{Path, PathBuf},
	sync::atomic::{AtomicU64, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use sha2::{Digest as _, Sha256};
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::VSIXInstaller::Archive::Extract::Normalise_Platform;
