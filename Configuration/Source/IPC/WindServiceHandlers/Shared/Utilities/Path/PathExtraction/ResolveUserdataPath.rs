//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::ResolveUserdataPath: remap /User onto the userdata base
//!

/// Joins a `/User/...` or `/User` path onto the userdata base directory.
pub(super) fn Fn(Path:&str) -> String {
	if !Path.starts_with("/User/") && Path != "/User" {
		return Path.to_string();
	}

	let Resolved = format!("{}{}", get_userdata_base_dir(), Path);

	dev_log!("vfs", "resolve_userdata: {} -> {}", Path, Resolved);

	Resolved
}

use crate::dev_log;

use super::super::UserdataDir::Get::Fn as get_userdata_base_dir;
