//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Parse_Version_Core: Parse_Version_Core

/// Parses the numeric `major.minor.patch` core of one version string.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Version:&str) -> Option<(u64, u64, u64)> {
	let Core = Version.trim().split(['-', '+']).next()?;

	let mut Parts = Core.split('.');

	let Major = Parts.next()?.parse::<u64>().ok()?;

	let Minor = Parts.next().unwrap_or("0").parse::<u64>().ok()?;

	let Patch = Parts.next().unwrap_or("0").parse::<u64>().ok()?;

	Some((Major, Minor, Patch))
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
