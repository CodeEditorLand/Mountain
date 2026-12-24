//! # LibraryMountain::ExtensionManagement::Enablement::Persist::SetEnabledScoped: SetEnabledScoped

/// Persist the enabled override list for one scope: `Workspace = false` writes
/// the global memento and global storage provider; `Workspace = true` writes
/// the workspace memento and workspace storage provider.
pub async fn Fn(
	Environment:&MountainEnvironment,

	IDs:&[String],

	Workspace:bool,
) {
	SetScoped::Fn(
		Environment,
		crate::Constants::EnabledExtensionsStoragePath,
		IDs,
		Workspace,
	)
	.await;
}

use std::sync::Mutex;

use Common::{
	Environment::Requires::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

use crate::ExtensionManagement::Enablement::Persist::SetScoped;
