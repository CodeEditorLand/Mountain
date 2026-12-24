//! # LibraryMountain::ExtensionManagement::Gallery::Api::Search::Search_With: Search_With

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

use crate::ExtensionManagement::Gallery::Api::Search::Search_With_Options;
use crate::ExtensionManagement::Gallery::Options::Query_Options;

/// Optioned gallery search; see the module contract for the option spellings.
///
/// # Errors
///
/// Same as `Search`.
pub async fn Fn(
	Query:&str,

	Offset:u64,

	Size:u64,

	SortBy:&str,

	SortOrder:&str,

	Category:&str,

	TargetPlatform:&str,
) -> Result<Value, String> {
	Search_With_Options::Fn(
		Query,
		Offset,
		Size,
		SortBy,
		SortOrder,
		Category,
		TargetPlatform,
		&Query_Options::Struct::default(),
	)
	.await
}
