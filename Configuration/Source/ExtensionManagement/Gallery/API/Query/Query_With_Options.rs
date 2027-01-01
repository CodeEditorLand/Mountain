//! # LibraryMountain::ExtensionManagement::Gallery::API::Query::Query_With_Options: Query_With_Options

/// Identifier query with pre-release and `engines.vscode` compatibility
/// filters. See `Query_With`.
///
/// # Errors
///
/// Same as `Query_With`.
pub async fn Fn(
	IDs: &[String],

	Version: &str,

	TargetPlatform: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Result<Vec<Value>, String> {
	Query_Internal::Fn(IDs, Version, TargetPlatform, true, Options).await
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
