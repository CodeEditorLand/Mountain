//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Is_SHA256_Hex: Is_SHA256_Hex

/// Whether `Text` is a 64-character hexadecimal SHA-256 digest, delegated to
/// `Hosted::Digest::Is_Valid` (either letter case).
pub(in crate::ExtensionManagement::Gallery) fn Fn(Text: &str) -> bool {
	Hosted::Digest::Is_Valid::Fn(Text)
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
