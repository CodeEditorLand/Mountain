//! # LibraryMountain::ExtensionManagement::Gallery::API::Search::Search: Search

/// Free-text gallery search: `{ galleryExtensions, total }`.
///
/// An empty query asks the registry for the most-installed extensions (the
/// workbench's default Marketplace view).
///
/// # Errors
///
/// Returns an error string when the client cannot be built, the request fails,
/// the status is not successful, or the body is unreadable.
pub async fn Fn(Query: &str, Offset: u64, Size: u64) -> Result<Value, String> {
	Search_With::Fn(Query, Offset, Size, "", "", "", "").await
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

use crate::ExtensionManagement::Gallery::API::Search::Search_With;
