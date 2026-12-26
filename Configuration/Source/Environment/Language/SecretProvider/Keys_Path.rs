//! # LibraryMountain::Environment::Language::SecretProvider::Keys_Path: fn

/// The persisted secret-key index path: extension id -> `{ keys: [...] }`.
///
/// Only key names are stored; values stay in the OS keyring.
pub(crate) fn Fn() -> std::path::PathBuf {

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("secrets.keys.json")
}

use Common::{
	Error::Common as Error_Common,
	Secret,
	Secret::Provider::Trait as _,
};

use async_trait::async_trait;

use keyring_core::{Entry, Error as KeyringError};

use serde_json::{Value, json};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::dev_log;
