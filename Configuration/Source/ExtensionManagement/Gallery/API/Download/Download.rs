//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Download: Download

/// The VSIX bytes for `Identifier` at `Version`, fetched whole and written
/// under `<FiddeeRoot>/cache/extensions/` with the platform-selected asset.
///
/// Returns the `file://` URI component the workbench's `extensions:download`
/// caller revives. A failed fetch or write leaves the previous cache file
/// intact.
///
/// # Errors
///
/// Returns an error string for a non-`publisher.name` identifier, an unsafe
/// identifier/version segment, client build or request failure, non-success
/// metadata status, unreadable metadata, a missing download asset, or a cache
/// directory/write failure.
pub async fn Fn(Identifier: &str, Version: &str) -> Result<Value, String> {
	Download_With::Fn(Identifier, Version, "").await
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

use crate::ExtensionManagement::Gallery::API::Download::Download_With;
