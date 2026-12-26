//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Is_PreRelease: Is_PreRelease

/// Whether a version string carries a semver pre-release suffix
/// (`1.2.3-beta.1`); build metadata (`+build`) does not count.
pub fn Fn(Version:&str) -> bool {

	let Core = Version.split('+').next().unwrap_or(Version);

	Core.split_once('-').is_some()
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
