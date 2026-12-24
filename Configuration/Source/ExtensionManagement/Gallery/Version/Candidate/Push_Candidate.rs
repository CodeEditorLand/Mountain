//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Push_Candidate: Push_Candidate

/// Adds one version row to `Out` when its version string is safe.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Out:&mut Vec<Version_Candidate::Struct>, Version:&str, Row:&Value) {
	if Version.is_empty() || !Is_Safe_Segment::Fn(Version) {
		return;
	}

	let TargetPlatform = Row
		.get("targetPlatform")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.unwrap_or("universal")
		.to_string();

	let Download = Row
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.or_else(|| Row.get("download").and_then(Value::as_str))
		.unwrap_or("")
		.to_string();

	let Engines = Row.get("engines").cloned().or_else(|| {
		Row.get("properties")
			.and_then(|Properties| Properties.get("engines"))
			.cloned()
	});

	let PreRelease = Row
		.get("preRelease")
		.and_then(Value::as_bool)
		.or_else(|| Row.get("isPreReleaseVersion").and_then(Value::as_bool))
		.unwrap_or_else(|| Is_PreRelease::Fn(Version));

	let (Signature, Translations) = Version_Assets::Fn(Row);

	Out.push(Version_Candidate::Struct {
		Version:Version.to_string(),
		TargetPlatform,
		Download,
		Engines,
		PreRelease,
		Signature,
		Translations,
	});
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

use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;
use crate::ExtensionManagement::Gallery::Platform::Version::Is_PreRelease;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Assets;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate;
