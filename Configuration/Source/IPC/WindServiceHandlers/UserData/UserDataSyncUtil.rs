//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSyncUtil: user data sync util channel
//!
//! ## Contract
//!
//! - The upstream desktop shared process resolves `IUserDataSyncUtilService`
//!   through the workbench renderer: `userDataSyncUtil:*` calls are proxied to
//!   the in-renderer sync util implementation (`getDefaultIgnoredSettings`,
//!   keybinding resolution, formatting options). The Rest loopback reaches
//!   Mountain rather than the renderer, so Mountain answers the channel here.
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `userDataSyncUtil:*`:
//!   - `resolveDefaultCoreIgnoredSettings` / `resolveDefaultIgnoredSettings` →
//!     the upstream default ignored settings list (the who-is-who of
//!     machine-specific keys; see the literal list below) as a JSON array;
//!   - `resolveUserBindings` → `{}` when no user binding list is supplied,
//!     otherwise one entry per supplied binding string mapped to itself;
//!   - `resolveFormattingOptions` → the default formatting options `{ eol:
//!     "\n", insertSpaces: true, tabSize: 4 }` when no model exists;
//!   - unknown `userDataSyncUtil:*` commands return `None`.
//! - `MUST NOT` fabricate keybindings or parse settings files: only the
//!   upstream defaults are answered, and the renderer-backed resolution runs in
//!   the workbench.
//!
//! ## Limits
//!
//! - Does not read the user keybindings file or editor model; a real
//!   renderer-backed resolution is the stock renderer's own
//!   `IUserDataSyncUtilService` when the engine runs in the renderer.
//! - Arguments are validated per command; unknown extra arguments are ignored.

/// The upstream default ignored settings (machine-specific keys the stock
/// sync never syncs): one key per entry.
pub const DefaultIgnoredSettings: [&str; 24] = [
	"remote.SSH.defaultExtensions",
	"remote.SSH.path",
	"remote.SSH.configFile",
	"remote.SSH.defaultForwardedPorts",
	"remote.SSH.remotePlatform",
	"remote.SSH.useLocalServer",
	"remote.SSH.useExecServer",
	"remote.SSH.showLoginTerminal",
	"remote.SSH.lockfilesInTmp",
	"remote.SSH.enableDynamicForwarding",
	"remote.SSH.enableRemoteCommand",
	"remote.SSH.localServerDownload",
	"remote.SSH.remoteServerListenOnSocket",
	"remote.SSH.connectTimeout",
	"http.proxy",
	"http.proxyStrictSSL",
	"http.proxyAuthorization",
	"http.proxySupport",
	"http.systemCertificates",
	"http.noProxy",
	"http.experimental.systemCertificatesV2",
	"http.fetchAdditionalSupport",
	"terminal.integrated.defaultProfile.windows",
	"terminal.integrated.defaultProfile.linux",
];

/// Dispatches one `userDataSyncUtil:*` command, or `None` when unknown.
pub fn Route(
	Command: &str,

	Arguments: &[Value],
) -> Option<Result<Value, String>> {
	match Command {
		"userDataSyncUtil:resolveDefaultIgnoredSettings"
		| "userDataSyncUtil:resolveDefaultCoreIgnoredSettings" => {
			Some(Ok(json!(DefaultIgnoredSettings)))
		},

		"userDataSyncUtil:resolveUserBindings" => {
			let Bindings = Arguments
				.first()
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			let mut Map = serde_json::Map::new();

			for Binding in Bindings {
				if let Some(Text) = Binding.as_str() {
					Map.insert(
						Text.to_string(),
						Value::String(Text.to_string()),
					);
				}
			}

			Some(Ok(Value::Object(Map)))
		},

		"userDataSyncUtil:resolveFormattingOptions" => {
			Some(Ok(json!({
				"eol": "\n",
				"insertSpaces": true,
				"tabSize": 4,
			})))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn UserDataSyncUtil_Answers_Upstream_Defaults() {
		assert_eq!(
			Route("userDataSyncUtil:resolveDefaultCoreIgnoredSettings", &[])
				.expect("ignored settings arm")
				.unwrap(),
			json!(DefaultIgnoredSettings)
		);

		assert_eq!(
			Route(
				"userDataSyncUtil:resolveUserBindings",
				&[json!(["ctrl+k ctrl+o"])],
			)
			.expect("bindings arm")
			.unwrap(),
			json!({ "ctrl+k ctrl+o": "ctrl+k ctrl+o" })
		);

		assert_eq!(
			Route("userDataSyncUtil:resolveFormattingOptions", &[])
				.expect("formatting arm")
				.unwrap(),
			json!({ "eol": "\n", "insertSpaces": true, "tabSize": 4 })
		);

		assert!(Route("userDataSyncUtil:unknown", &[]).is_none());
	}

	use super::*;
}

use serde_json::{Value, json};
