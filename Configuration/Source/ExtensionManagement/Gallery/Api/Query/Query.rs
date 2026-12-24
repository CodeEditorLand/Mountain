//! # LibraryMountain::ExtensionManagement::Gallery::Api::Query::Query: Query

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

use crate::ExtensionManagement::Gallery::Api::Query::Query_With;

/// One registry entry per `publisher.name` identifier; an identifier the
/// registry does not know is skipped, never an error for the whole list.
///
/// # Errors
///
/// Returns an error string when the client cannot be built or a request fails
/// to send; per-id non-success responses and unreadable bodies are skipped.
pub async fn Fn(IDs:&[String]) -> Result<Vec<Value>, String> {
	Query_With::Fn(IDs, "", "").await
}
