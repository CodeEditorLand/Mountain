//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Sibling_Name: Sibling_Name

/// A unique hidden sibling name under the install root for one staging or
/// backup directory.
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	Base:&str,
	Kind:&str,
) -> String {
	let Stamp = Hosted::Time::Now_Nanos::Fn();

	format!(
		".{Base}.{Kind}-{}-{Stamp}-{}",
		std::process::id(),
		Staging_Counter::Const.fetch_add(1, Ordering::Relaxed)
	)
}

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
	ExtensionManagement::VSIXInstaller::Archive::Extract::Staging_Counter,
	dev_log,
};
