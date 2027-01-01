//! # LibraryMountain::ExtensionManagement::Gallery::Sort::Normalize_SortBy: Normalize_SortBy

/// Maps a workbench `SortBy` value (or a registry spelling) to the Open VSX
/// `sortBy` parameter; `None` leaves the registry's relevance order.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	SortBy: &str,
) -> Option<&'static str> {
	match SortBy.trim() {
		"LastUpdatedDate" | "PublishedDate" | "timestamp" | "updateDate" => {
			Some("timestamp")
		},

		"InstallCount" | "downloadCount" | "installs" => Some("downloadCount"),

		"AverageRating" | "WeightedRating" | "averageRating" | "rating" => {
			Some("averageRating")
		},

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
