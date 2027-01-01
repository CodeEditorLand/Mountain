//! # LibraryMountain::ExtensionManagement::Gallery::API::Query::Query_Latest_Options: Query_Latest_Options

/// Multi-id query with pre-release and `engines.vscode` compatibility filters.
/// See `Query_Latest`.
///
/// # Errors
///
/// Same as `Query_With`.
pub async fn Fn(
	IDs: &[String],

	TargetPlatform: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Result<Vec<Value>, String> {
	Query_Internal::Fn(IDs, "", TargetPlatform, false, Options).await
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
	API::Query::Query_Internal,
	Options::Query_Options,
};
