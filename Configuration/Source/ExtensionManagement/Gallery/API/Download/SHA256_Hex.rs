//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::SHA256_Hex: SHA256_Hex

/// Lowercase hexadecimal SHA-256 of a byte slice.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Bytes:&[u8]) -> String {

	use sha2::{Digest as _, Sha256};

	hex::encode(Sha256::digest(Bytes))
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
