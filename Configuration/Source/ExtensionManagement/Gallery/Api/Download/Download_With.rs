//! # LibraryMountain::ExtensionManagement::Gallery::Api::Download::Download_With: Download_With

/// Platform-aware download; see `Download`.
///
/// # Errors
///
/// Same as `Download`.
pub async fn Fn(
	Identifier:&str,

	Version:&str,

	TargetPlatform:&str,
) -> Result<Value, String> {
	Download_With_Options::Fn(
		Identifier,
		Version,
		TargetPlatform,
		&Query_Options::Struct::default(),
	)
	.await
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

use crate::ExtensionManagement::Gallery::Api::Download::Download_With_Options;
use crate::ExtensionManagement::Gallery::Options::Query_Options;
