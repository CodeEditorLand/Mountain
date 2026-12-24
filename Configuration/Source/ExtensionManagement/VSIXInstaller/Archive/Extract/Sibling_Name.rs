//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Sibling_Name: Sibling_Name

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

use crate::ExtensionManagement::VSIXInstaller::Archive::Extract::Staging_Counter;

/// A unique hidden sibling name under the install root for one staging or
/// backup directory.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(Base:&str, Kind:&str) -> String {
	let Stamp = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	format!(
		".{Base}.{Kind}-{}-{Stamp}-{}",
		std::process::id(),
		Staging_Counter::Const.fetch_add(1, Ordering::Relaxed)
	)
}
