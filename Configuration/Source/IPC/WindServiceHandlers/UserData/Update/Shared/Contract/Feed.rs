//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Contract::Feed::Const: Feed
//!

/// The release feed the update check reads.
pub(in crate::IPC::WindServiceHandlers::UserData::Update::Shared) const Const:&str =
	"https://api.github.com/repos/CodeEditorLand/Land/releases/latest";

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;
