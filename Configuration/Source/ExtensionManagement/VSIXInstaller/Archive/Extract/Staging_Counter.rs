//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Archive::Extract::Staging_Counter: Staging_Counter

/// Monotonic suffix for staging/backup directory names.
pub(in crate::ExtensionManagement::VSIXInstaller) static Const:AtomicU64 =
	AtomicU64::new(0);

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
