//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Is_SHA256_Hex: Is_SHA256_Hex

/// Whether `Text` is a 64-character hexadecimal SHA-256 digest.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Text:&str) -> bool {

	Text.len() == 64
		&& Text.chars().all(|Character| Character.is_ascii_hexdigit())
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
