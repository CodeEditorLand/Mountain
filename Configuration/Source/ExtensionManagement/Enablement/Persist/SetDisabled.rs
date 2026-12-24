//! # LibraryMountain::ExtensionManagement::Enablement::Persist::SetDisabled: SetDisabled

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use crate::ExtensionManagement::Enablement::Persist::SetDisabledScoped;

/// Persist the disabled list under the storage key and update the global
/// memento and storage provider.
pub async fn Fn(Environment:&MountainEnvironment, IDs:&[String]) {
	SetDisabledScoped::Fn(Environment, IDs, false).await;
}
