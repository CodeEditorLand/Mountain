//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Platform_From_VSIX_Name: Platform_From_VSIX_Name

/// The platform encoded in a VSIX file name: gallery cache
/// `<publisher>.<name>-<version>@<platform>.vsix` or VS Code's download
/// `<publisher>.<name>-<version>-<platform>.vsix`.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	VSIXPath:&Path,
) -> Option<String> {
	let Stem = VSIXPath.file_stem()?.to_str()?;

	Hosted::ExtensionCompatibility::TargetPlatform::Target_Platform_From_File_Name::Fn(Stem)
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
use zip::ZipArchive;
use Common::Probe::VSIX::{ManifestEntry, PayloadPrefix};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
