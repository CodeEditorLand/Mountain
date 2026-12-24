//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Cache::Cache_Directory::Fn: Cache_Directory
//!

/// Where downloaded installers are kept: `~/.fcd/cache/updates`.
pub fn Fn() -> PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("cache")
		.join("updates")
}

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;
