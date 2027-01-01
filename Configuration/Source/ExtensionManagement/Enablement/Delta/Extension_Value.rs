//! # LibraryMountain::ExtensionManagement::Enablement::Delta::Extension_Value: Extension_Value

/// The serialized descriptor for one scanned extension, matched
/// case-insensitively.
pub(in crate::ExtensionManagement::Enablement) fn Fn(
	Environment:&MountainEnvironment,

	ID:&str,
) -> Option<Value> {

	let Collection = &Environment.ApplicationState.Extension.ScannedExtensions;

	(match Collection.Get(ID) {
		Some(Each) => Some(Each),

		None => {
			Collection
				.GetAll()
				.into_iter()
				.find(|(Key, _)| Key.eq_ignore_ascii_case(ID))
				.map(|(_, Each)| Each)
		},
	})
	.and_then(|Each| serde_json::to_value(Each).ok())
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
