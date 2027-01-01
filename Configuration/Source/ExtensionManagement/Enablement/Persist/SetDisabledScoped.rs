//! # LibraryMountain::ExtensionManagement::Enablement::Persist::SetDisabledScoped: SetDisabledScoped

/// Persist the disabled list for one scope: `Workspace = false` writes the
/// global memento and global storage provider; `Workspace = true` writes the
/// workspace memento and workspace storage provider.
pub async fn Fn(
	Environment:&MountainEnvironment,

	IDs:&[String],

	Workspace:bool,
) {

	SetScoped::Fn(
		Environment,

		crate::Constants::DisabledExtensionsStoragePath,

		IDs,

		Workspace,
	)
	.await;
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
	ExtensionManagement::Enablement::Persist::SetScoped,
	dev_log,
};
