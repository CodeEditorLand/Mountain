//! # LibraryMountain::ExtensionManagement::Gallery::API::Query::Query_With: Query_With

/// Identifier query with an optional version and target platform. The
/// workbench's substitute gallery calls this with identifiers only; the
/// version/platform arguments serve callers that already know them.
///
/// # Errors
///
/// Returns an error string for an unsafe requested version or when the client
/// cannot be built; per-id failures are skipped.
pub async fn Fn(
	IDs:&[String],

	Version:&str,

	TargetPlatform:&str,
) -> Result<Vec<Value>, String> {

	Query_Internal::Fn(
		IDs,

		Version,

		TargetPlatform,

		true,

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
	API::Query::Query_Internal,
	Options::Query_Options,
};
