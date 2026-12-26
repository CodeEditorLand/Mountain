//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Unique: Unique

/// A process-unique token for the atomic download temp file.
pub(in crate::ExtensionManagement::Gallery) fn Fn() -> String {

	format!(
		"{}-{}",

		std::process::id(),

		Unique_Counter::Const.fetch_add(1, AtomicOrdering::Relaxed)
	)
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

use crate::ExtensionManagement::Gallery::Transport::Unique_Counter;
