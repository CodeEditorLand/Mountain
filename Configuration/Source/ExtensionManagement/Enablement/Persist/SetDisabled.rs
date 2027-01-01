//! # LibraryMountain::ExtensionManagement::Enablement::Persist::SetDisabled: SetDisabled

/// Persist the disabled list under the storage key and update the global
/// memento and storage provider.
pub async fn Fn(Environment:&MountainEnvironment, IDs:&[String]) {

	SetDisabledScoped::Fn(Environment, IDs, false).await;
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
	ExtensionManagement::Enablement::Persist::SetDisabledScoped,
	dev_log,
};
