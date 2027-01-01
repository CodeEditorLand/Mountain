//! # LibraryMountain::ExtensionManagement::Enablement::Delta::Remember: Remember

/// Record the disabled set the boot path already applied to Cocoon's init
/// payload, so the first runtime change diffs against the real state.
pub fn Fn(Environment:&MountainEnvironment) {

	let Current = Disabled::Fn(Environment);

	match Applied::Const.lock() {
		Ok(mut Guard) => {
			*Guard = Some(Current);
		},

		Err(_) => {},
	}
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};

use serde_json::{Value, json};

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ExtensionManagement::Enablement::{Delta::Applied, Query::Disabled},
	dev_log,
};
