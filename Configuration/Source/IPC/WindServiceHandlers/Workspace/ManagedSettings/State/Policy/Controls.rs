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
pub fn Fn() -> &'static [(&'static str, Kind::PolicyKindEnum)] {
	&[
		("permissions.ask", Kind::PolicyKindEnum::String),
		("permissions.allow", Kind::PolicyKindEnum::String),
		("permissions.deny", Kind::PolicyKindEnum::String),
		("permissions.defaultMode", Kind::PolicyKindEnum::String),
		(
			"permissions.disableAssistedPermissionsMode",
			Kind::PolicyKindEnum::Boolean,
		),
		(
			"permissions.disableBypassPermissionsMode",
			Kind::PolicyKindEnum::String,
		),
		("permissions.limitTo", Kind::PolicyKindEnum::String),
		("permissions.model", Kind::PolicyKindEnum::String),
		("forceRemoteSettingsRefresh", Kind::PolicyKindEnum::Boolean),
		("strictKnownMarketplaces", Kind::PolicyKindEnum::String),
		("vscode.temporaryAllowLocalHarness", Kind::PolicyKindEnum::Boolean),
		("vscode.allowedHarnesses", Kind::PolicyKindEnum::String),
		("sandbox.enabled", Kind::PolicyKindEnum::Boolean),
		("sandbox.sandboxMcpServers", Kind::PolicyKindEnum::Boolean),
		("sandbox.sandboxLSPServers", Kind::PolicyKindEnum::Boolean),
		("sandbox.auth.git", Kind::PolicyKindEnum::Boolean),
		("sandbox.auth.gh", Kind::PolicyKindEnum::Boolean),
		("sandbox.allowBypass", Kind::PolicyKindEnum::Boolean),
		(
			"sandbox.userPolicy.network.allowOutbound",
			Kind::PolicyKindEnum::Boolean,
		),
		(
			"sandbox.userPolicy.network.allowLocalNetwork",
			Kind::PolicyKindEnum::Boolean,
		),
		(
			"sandbox.userPolicy.network.allowedHosts",
			Kind::PolicyKindEnum::String,
		),
		(
			"sandbox.userPolicy.filesystem.readwritePaths",
			Kind::PolicyKindEnum::String,
		),
		(
			"sandbox.userPolicy.filesystem.readonlyPaths",
			Kind::PolicyKindEnum::String,
		),
		(
			"sandbox.userPolicy.filesystem.deniedPaths",
			Kind::PolicyKindEnum::String,
		),
		("sandbox.allowDevToolAccess", Kind::PolicyKindEnum::Boolean),
		("autoTier", Kind::PolicyKindEnum::String),
		("fusionTier", Kind::PolicyKindEnum::String),
		("communication.support.url", Kind::PolicyKindEnum::String),
		("telemetry.capture.prompts", Kind::PolicyKindEnum::Boolean),
		("telemetry.capture.responses", Kind::PolicyKindEnum::Boolean),
		("telemetry.capture.toolArguments", Kind::PolicyKindEnum::Boolean),
		("telemetry.capture.toolOutput", Kind::PolicyKindEnum::Boolean),
		("telemetry.capture.policyDetail", Kind::PolicyKindEnum::Boolean),
	]
}

use super::Kind;
