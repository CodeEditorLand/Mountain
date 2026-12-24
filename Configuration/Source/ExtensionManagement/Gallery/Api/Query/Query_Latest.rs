//! # LibraryMountain::ExtensionManagement::Gallery::Api::Query::Query_Latest: Query_Latest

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

use crate::ExtensionManagement::Gallery::Api::Query::Query_Internal;
use crate::ExtensionManagement::Gallery::Options::Query_Options;

/// Identifier query that returns only the primary version per id, for
/// multi-id `getExtensions` lookups whose consumers only read `versions[0]`.
///
/// # Errors
///
/// Same as `Query_With`.
pub async fn Fn(
	IDs:&[String],

	TargetPlatform:&str,
) -> Result<Vec<Value>, String> {
	Query_Internal::Fn(IDs, "", TargetPlatform, false, &Query_Options::Struct::default())
		.await
}
