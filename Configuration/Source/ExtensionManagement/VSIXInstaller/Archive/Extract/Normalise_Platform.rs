//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Normalise_Platform: Normalise_Platform

/// Normalises a requested target platform; `universal`, `undefined`, `unknown`
/// and unsafe values mean a universal install (`None`).
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	Raw:&str,
) -> Option<String> {
	Hosted::ExtensionCompatibility::Normalize_Target_Platform(Raw)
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
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};
