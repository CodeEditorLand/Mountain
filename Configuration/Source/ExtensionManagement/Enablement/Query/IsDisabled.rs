//! # LibraryMountain::ExtensionManagement::Enablement::Query::IsDisabled: IsDisabled

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use crate::ExtensionManagement::Enablement::Query::Disabled;

/// Whether one extension identifier is disabled.
pub fn Fn(Environment:&MountainEnvironment, ID:&str) -> bool {
	let Lower = ID.to_lowercase();

	Disabled::Fn(Environment).iter().any(|Each| Each == &Lower)
}
