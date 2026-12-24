//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Platform_Rank: Platform_Rank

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

/// Orders a version's platform row: exact match first, universal second, other
/// platforms last.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Platform:&str, Wanted:&str) -> u8 {
	if !Wanted.is_empty()
		&& Wanted != "undefined"
		&& Platform.eq_ignore_ascii_case(Wanted)
	{
		0
	} else if Platform.is_empty() || Platform.eq_ignore_ascii_case("universal")
	{
		1
	} else {
		2
	}
}
