//! # LibraryMountain::ExtensionManagement::Gallery::Sort::Client_Sort_Key: Client_Sort_Key

/// The client-side sort field for the two `SortBy` values Open VSX does not
/// sort by.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	SortBy: &str,
) -> Option<&'static str> {
	match SortBy.trim() {
		"Title" | "title" | "name" => Some("displayName"),

		"PublisherName" | "publisher" => Some("publisherDisplayName"),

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
