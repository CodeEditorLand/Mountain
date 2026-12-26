//! # LibraryMountain::ExtensionManagement::Gallery::API::Manifest::Now_Seconds: Now_Seconds

/// Seconds since the Unix epoch; kept for callers that need a clock reading
/// without pulling `SystemTime` into their module.
pub fn Fn() -> u64 {

	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|Each| Each.as_secs())
		.unwrap_or(0)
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
