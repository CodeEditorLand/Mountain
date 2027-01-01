//! # LibraryMountain::ExtensionManagement::Gallery::Sort::Normalize_SortOrder: Normalize_SortOrder

/// Maps a workbench `SortOrder` enum/name to the registry's `asc`/`desc`.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	SortOrder: &str,
) -> Option<&'static str> {
	match SortOrder.trim() {
		"Ascending" | "asc" | "1" => Some("asc"),

		"Descending" | "desc" | "2" => Some("desc"),

		_ => None,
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
