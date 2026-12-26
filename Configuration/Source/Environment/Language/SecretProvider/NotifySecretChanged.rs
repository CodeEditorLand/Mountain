//! # LibraryMountain::Environment::Language::SecretProvider::NotifySecretChanged: fn

/// Sends `$onDidChangePassword` to `cocoon-main` after a secret write/delete.
///
/// Only the extension identifier and key cross the wire; the secret value is
/// never included or logged. A missing extension host is logged and swallowed.
///
/// `ReactorProviders` classification: a fire-and-forget notification, not a
/// provider invocation, so it stays on `SendNotification`.
pub(crate) async fn Fn(ExtensionIdentifier:&str, Key:&str) {
	if let Err(Error) = crate::Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$onDidChangePassword".to_string(),
		json!({
			"extensionId": ExtensionIdentifier,

			"key": Key,
		}),
	)
	.await
	{
		dev_log!(
			"storage-verbose",
			"warn: [SecretProvider] $onDidChangePassword notify failed for \
			 ext '{}' key '{}': {:?}",
			ExtensionIdentifier,
			Key,
			Error
		);
	}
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
