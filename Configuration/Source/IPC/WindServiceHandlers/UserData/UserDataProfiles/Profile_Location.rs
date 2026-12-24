//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Profile_Location: profile URI payload
//!

/// Builds the URI payload object for one profile directory.
pub(super) fn Fn(Path:&std::path::Path) -> Value {
	crate::VSCode::base::common::uri::URI::file::Fn(Path.to_string_lossy())
}

use serde_json::Value;
