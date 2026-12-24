//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Contract::Current_Version::Fn: Current_Version
//!

/// The version of this build.
pub fn Fn() -> String { env!("CARGO_PKG_VERSION").to_string() }

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;
