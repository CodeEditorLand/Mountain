//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Secrets::Key: workbench secret key shapes
//!
//! ## Contract
//!
//! - `Extension::Fn(&str, &str) -> String`: builds the workbench secret key for
//!   an extension secret in the `MainThreadSecretState` shape
//!   (`JSON.stringify({ extensionId, key })`, keys in `extensionId, key`
//!   order).
//! - `MUST` match the upstream workbench key shape so `context.secrets` and
//!   legacy MainThread `getPassword`/`setPassword`/`deletePassword` calls read
//!   and write the same keyring entry.
//!
//! ## Limits
//!
//! - Does not validate the extension identifier or key; callers pass strings.

/// Builds the workbench secret key for an extension secret.
pub(crate) fn Extension(ExtensionIdentifier: &str, Key: &str) -> String {
	serde_json::json!({ "extensionId": ExtensionIdentifier, "key": Key })
		.to_string()
}

/// Filters workbench secret keys down to the `key` names for
/// `ExtensionIdentifier`.
pub(crate) fn ExtensionKeys(
	Keys: Vec<String>,

	ExtensionIdentifier: &str,
) -> Vec<String> {
	Keys.into_iter()
		.filter_map(|FullKey| {
			let Parsed =
				serde_json::from_str::<serde_json::Value>(&FullKey).ok()?;

			if Parsed.get("extensionId").and_then(serde_json::Value::as_str)
				== Some(ExtensionIdentifier)
			{
				Parsed
					.get("key")
					.and_then(serde_json::Value::as_str)
					.map(str::to_string)
			} else {
				None
			}
		})
		.collect()
}

#[cfg(test)]
mod Test {
	#[test]
	fn extension_key_matches_upstream_main_thread_secret_state_shape() {
		assert_eq!(
			Extension("vscode.github-authentication", "github.auth"),
			"{\"extensionId\":\"vscode.github-authentication\",\"key\":\"github.auth\"}"
		);
	}

	use super::*;
}
