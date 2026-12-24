//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Compare_Version: Compare_Version

/// Compares two registry version strings (semver order: prerelease below the
/// matching release, numeric segments numerically, non-numeric lexically).
/// Shared with the scanner so duplicate-version selection uses one ordering.
pub(crate) fn Fn(Left:&str, Right:&str) -> Ordering {
	let (Left_Core, Left_Pre) = match Left.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Left, None),
	};

	let (Right_Core, Right_Pre) = match Right.split_once('-') {
		Some((Core, Pre)) => (Core, Some(Pre)),

		None => (Right, None),
	};

	let Core = Compare_Core::Fn(Left_Core, Right_Core);

	if Core != Ordering::Equal {
		return Core;
	}

	match (Left_Pre, Right_Pre) {
		(None, None) => Ordering::Equal,

		(None, Some(_)) => Ordering::Greater,

		(Some(_), None) => Ordering::Less,

		(Some(Left), Some(Right)) => Compare_Pre::Fn(Left, Right),
	}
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

use crate::ExtensionManagement::Gallery::Platform::Version::Compare_Core;
use crate::ExtensionManagement::Gallery::Platform::Version::Compare_Pre;
