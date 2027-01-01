//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Registry::New: construct the profile registry

impl UserDataProfilesRegistryRow {
	/// Creates the registry seeded with the built-in `default` profile.
	pub(in crate::IPC::WindServiceHandlers::UserData::UserDataProfiles) fn New()
	-> Self {
		let mut Profiles = BBTreeMap::new();

		let _ = Profiles.insert("default".to_string(), Default_Profile::Fn());

		Self {
			Profiles,

			Order: vec!["default".to_string()],

			Workspace_Profiles: BBTreeMap::new(),

			Transient: Vec::new(),
		}
	}
}

use bbtree::unsync::BBTreeMap;

use super::{super::Default_Profile, UserDataProfilesRegistryRow};
