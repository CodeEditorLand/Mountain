//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Normalise_Platform: Normalise_Platform

/// Normalises a requested target platform; `universal`, `undefined`, `unknown`
/// and unsafe values mean a universal install (`None`).
pub(in crate::ExtensionManagement::VSIXInstaller) fn Fn(
	Raw:&str,
) -> Option<String> {
	let Text = Raw.trim().to_lowercase();

	if Text.is_empty()
		|| matches!(Text.as_str(), "universal" | "undefined" | "unknown")
	{
		return None;
	}

	if Text.len() > 64
		|| !Text.chars().all(|Character| {
			Character.is_ascii_alphanumeric()
				|| matches!(Character, '-' | '_' | '.')
		}) {
		return None;
	}

	Some(Text)
}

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
