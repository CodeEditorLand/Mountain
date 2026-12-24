//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Default_Profile: built-in default profile
//!

/// The built-in `default` profile.
pub(super) fn Fn() -> Value {
	json!({
		"id": "default",
		"isDefault": true,
		"location": Profile_Location::Fn(&Profiles_Root::Fn().join("default")),
		"name": "Default",
		"transient": false,
		"workspaces": [],
	})
}

use serde_json::{Value, json};

use super::Profile_Location;
use super::Profiles_Root;
