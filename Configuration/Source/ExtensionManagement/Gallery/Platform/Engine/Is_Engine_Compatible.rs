//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Is_Engine_Compatible: Is_Engine_Compatible

/// Whether a manifest's `engines` object accepts `ProductVersion`. An empty
/// product version or a missing `engines.vscode` is treated as compatible so
/// callers that do not know the product version never drop entries.
pub fn Fn(Engines:&Value, ProductVersion:&str) -> bool {

	Is_Engine_Compatible_At::Fn(Engines, ProductVersion, None)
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

use crate::ExtensionManagement::Gallery::Platform::Engine::Is_Engine_Compatible_At;
