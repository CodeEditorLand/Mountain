//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Profile_Of: build a profile object
//!

/// Builds a profile object for `ID`.
pub(super) fn Fn(ID:&str, Name:&str, Transient:bool) -> Value {
	json!({
		"id": ID,
		"isDefault": false,
		"location": Profile_Location::Fn(&Profiles_Root::Fn().join(ID)),
		"name": Name,
		"transient": Transient,
		"workspaces": [],
	})
}

use serde_json::{Value, json};

use super::Profile_Location;
use super::Profiles_Root;
