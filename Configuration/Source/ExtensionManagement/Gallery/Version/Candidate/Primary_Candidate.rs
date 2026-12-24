//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Primary_Candidate: Primary_Candidate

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
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidates;

/// The candidate for an entry's primary `version`.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Entry:&Value) -> Option<Version_Candidate::Struct> {
	let Version = Entry.get("version").and_then(Value::as_str)?;

	if Version.is_empty() || !Is_Safe_Segment::Fn(Version) {
		return None;
	}

	let TargetPlatform = Entry
		.get("targetPlatform")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.unwrap_or("universal")
		.to_string();

	let Download = Entry
		.get("files")
		.and_then(|Files| Files.get("download"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let Engines = Entry
		.get("engines")
		.cloned()
		.or_else(|| {
			Entry
				.get("properties")
				.and_then(|Properties| Properties.get("engines"))
				.cloned()
		})
		.or_else(|| {
			Version_Candidates::Fn(Entry)
				.into_iter()
				.find(|Each| Each.Version == Version)
				.and_then(|Each| Each.Engines)
		});

	let PreRelease = Entry
		.get("preRelease")
		.and_then(Value::as_bool)
		.or_else(|| Entry.get("isPreReleaseVersion").and_then(Value::as_bool))
		.unwrap_or_else(|| Is_PreRelease::Fn(Version));

	let (Signature, Translations) = Version_Assets::Fn(Entry);

	Some(Version_Candidate::Struct {
		Version:Version.to_string(),
		TargetPlatform,
		Download,
		Engines,
		PreRelease,
		Signature,
		Translations,
	})
}
