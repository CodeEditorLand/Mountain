//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::State::Policy::Controls: control definitions
//!
//! ## Contract
//!
//! - `Fn() -> &'static [(&'static str, Kind::Enum)]`: the transport/control
//!   definitions always watched, mirroring
//!   `MANAGED_SETTINGS_CONTROL_DEFINITIONS`.
//!
//! ## Limits
//!
//! - Static list; order is preserved.

/// The transport/control definitions always watched, mirroring
/// `MANAGED_SETTINGS_CONTROL_DEFINITIONS`.
pub fn Fn() -> &'static [(&'static str, Kind::Enum)] {

	&[
		("permissions.ask", Kind::Enum::String),

		("permissions.allow", Kind::Enum::String),

		("permissions.deny", Kind::Enum::String),

		("permissions.defaultMode", Kind::Enum::String),

		("permissions.disableAssistedPermissionsMode", Kind::Enum::Boolean),

		("permissions.disableBypassPermissionsMode", Kind::Enum::String),

		("permissions.limitTo", Kind::Enum::String),

		("permissions.model", Kind::Enum::String),

		("forceRemoteSettingsRefresh", Kind::Enum::Boolean),

		("strictKnownMarketplaces", Kind::Enum::String),

		("vscode.temporaryAllowLocalHarness", Kind::Enum::Boolean),

		("vscode.allowedHarnesses", Kind::Enum::String),

		("sandbox.enabled", Kind::Enum::Boolean),

		("sandbox.sandboxMcpServers", Kind::Enum::Boolean),

		("sandbox.sandboxLspServers", Kind::Enum::Boolean),

		("sandbox.auth.git", Kind::Enum::Boolean),

		("sandbox.auth.gh", Kind::Enum::Boolean),

		("sandbox.allowBypass", Kind::Enum::Boolean),

		("sandbox.userPolicy.network.allowOutbound", Kind::Enum::Boolean),

		("sandbox.userPolicy.network.allowLocalNetwork", Kind::Enum::Boolean),

		("sandbox.userPolicy.network.allowedHosts", Kind::Enum::String),

		("sandbox.userPolicy.filesystem.readwritePaths", Kind::Enum::String),

		("sandbox.userPolicy.filesystem.readonlyPaths", Kind::Enum::String),

		("sandbox.userPolicy.filesystem.deniedPaths", Kind::Enum::String),

		("sandbox.allowDevToolAccess", Kind::Enum::Boolean),

		("autoTier", Kind::Enum::String),

		("fusionTier", Kind::Enum::String),

		("communication.support.url", Kind::Enum::String),

		("telemetry.capture.prompts", Kind::Enum::Boolean),

		("telemetry.capture.responses", Kind::Enum::Boolean),

		("telemetry.capture.toolArguments", Kind::Enum::Boolean),

		("telemetry.capture.toolOutput", Kind::Enum::Boolean),

		("telemetry.capture.policyDetail", Kind::Enum::Boolean),
	]
}

use super::Kind;
