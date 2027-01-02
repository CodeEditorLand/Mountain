//! # LibraryMountain::Environment::Language::SecretProvider::GetKeyringServiceName: constructs the service name for the keyring entry

/// Constructs the service name for the keyring entry.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	ExtensionIdentifier: &str,
) -> String {
	format!(
		"{}.{}",
		Environment.ApplicationHandle.package_info().name,
		ExtensionIdentifier
	)
}

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::SecretProviderTrait as _,
};
use async_trait::async_trait;
use keyring_core::{Entry, Error as KeyringError};
use serde_json::{Value, json};

use super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
