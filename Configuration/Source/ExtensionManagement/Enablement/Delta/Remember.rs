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
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use crate::ExtensionManagement::Enablement::Delta::Applied;
use crate::ExtensionManagement::Enablement::Query::Disabled;
