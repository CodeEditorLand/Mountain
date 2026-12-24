//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment: Is_Safe_Segment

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

/// Whether one registry path segment is safe to place in a URL path and a
/// cache filename: non-empty, not a dot segment, ASCII alphanumerics plus
/// `-_.+`, no separators, whitespace or control characters.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Text:&str) -> bool {
	if Text.is_empty() || Text.len() > 128 || Text == "." || Text == ".." {
		return false;
	}

	Text.chars().all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '-' | '_' | '.' | '+')
	})
}
