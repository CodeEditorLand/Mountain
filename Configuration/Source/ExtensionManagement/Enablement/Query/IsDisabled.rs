//! # LibraryMountain::ExtensionManagement::Enablement::Query::IsDisabled: IsDisabled

/// Whether one extension identifier is disabled.
pub fn Fn(Environment: &MountainEnvironment, ID: &str) -> bool {
	let Lower = ID.to_lowercase();

	Disabled::Fn(Environment).iter().any(|Each| Each == &Lower)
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
	ExtensionManagement::Enablement::Query::Disabled,
	dev_log,
};
