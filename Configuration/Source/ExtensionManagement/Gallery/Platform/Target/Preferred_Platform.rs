//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Preferred_Platform: Preferred_Platform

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

use crate::ExtensionManagement::Gallery::Platform::Target::Current_TargetPlatform;
use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;

/// Normalises a requested platform: an absent/`undefined` value becomes the
/// host platform, an unsafe value falls back to the host, and a concrete value
/// is lowercased to match the registry's keys.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Wanted:&str) -> String {
	let Requested = Wanted.trim().to_lowercase();

	match Requested.as_str() {
		"" | "undefined" => Current_TargetPlatform::Fn(),

		Other if Is_Safe_Segment::Fn(Other) => Other.to_string(),

		_ => Current_TargetPlatform::Fn(),
	}
}
