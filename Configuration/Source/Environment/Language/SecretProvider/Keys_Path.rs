//! # LibraryMountain::Environment::Language::SecretProvider::Keys_Path: persistence schema identifier for the secret-key index record

/// Persistence schema identifier for the secret-key index record.
pub(crate) const Schema: &str = "secret-index";

/// The persisted secret-key index path: extension id -> `{ keys: [...] }`.
///
/// Only key names are stored; values stay in the OS keyring. The file is a
/// typed versioned record owned by `Hosted::Persistence` (schema
/// `secret-index`); legacy bare-map files migrate on read.
pub(crate) fn Fn() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("secrets.keys.json")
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
