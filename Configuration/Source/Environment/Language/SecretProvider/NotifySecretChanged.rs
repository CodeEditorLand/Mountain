//! # LibraryMountain::Environment::Language::SecretProvider::NotifySecretChanged: sends `$onDidChangePassword` to `cocoon-main` after a secret write/delete

/// Sends `$onDidChangePassword` to `cocoon-main` after a secret write/delete.
///
/// Only the extension identifier and key cross the wire; the secret value is
/// never included or logged. A missing extension host is logged and swallowed.
///
/// `ReactorProviders` classification: a fire-and-forget notification, not a
/// provider request; no request/reply invocation is fabricated for it. With
/// `ReactorProviders` and `ReactorBestEffort` compiled, the wire is submitted
/// verbatim to the bounded `ReactorBestEffort::Submit` notification proactor
/// (counted/retried delivery); a non-accepted outcome is logged with its
/// bounded detail and kind. Otherwise the direct `SendNotification` route is
/// kept and a transport failure is logged and swallowed as before.
pub(crate) async fn Fn(ExtensionIdentifier: &str, Key: &str) {
	let Payload = json!({
		"extensionId": ExtensionIdentifier,

		"key": Key,
	});

	#[cfg(all(feature = "ReactorProviders", feature = "ReactorBestEffort"))]
	{
		if let Some(Detail) =
			crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
				&crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
				"$onDidChangePassword",

				Payload,
			),
			)

		{
			crate::dev_log!(
				"storage-verbose",

				"warn: [SecretProvider] $onDidChangePassword notify not accepted \
				 for ext '{}' key '{}': {}",
				ExtensionIdentifier,

				Key,

				Detail
			);
		}
	}

	#[cfg(not(all(
		feature = "ReactorProviders",
		feature = "ReactorBestEffort"
	)))]
	{
		M!(Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),
			"$onDidChangePassword".to_string(),
			Payload,
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
				"storage-verbose",
				"warn: [SecretProvider] $onDidChangePassword notify failed for \
				 ext '{}' key '{}': {:?}",
				ExtensionIdentifier,
				Key,
				Error
			)));
	}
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
