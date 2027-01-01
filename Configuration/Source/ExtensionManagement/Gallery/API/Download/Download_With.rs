//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Download_With: Download_With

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

		&Query_Options::OptionsQuery_Options::default(),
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

use crate::ExtensionManagement::Gallery::{
	API::Download::Download_With_Options,
	Options::Query_Options,
};
