//! # LibraryMountain::ExtensionManagement::Enablement::Delta::Applied: Applied

/// The disabled set the extension host was last given.
pub(in crate::ExtensionManagement::Enablement) static Const:Mutex<
	Option<Vec<String>>,

> = Mutex::new(None);

use std::sync::Mutex;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};

use serde_json::{Value, json};

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
