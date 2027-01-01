//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Unique_Counter: Unique_Counter

/// Monotonic suffix for temporary cache files.
pub(in crate::ExtensionManagement::Gallery) static Const: AtomicU64 =
	AtomicU64::new(0);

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
