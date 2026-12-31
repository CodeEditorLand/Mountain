//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Contract::Structured: structured setting table

/// Structured managed-settings keys and their encoders, mirroring the
/// upstream `STRUCTURED_MANAGED_SETTINGS` table.
pub(in crate::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize) const Const:&[(&str, Encode)] = &[
	("permissions.ask", Encode::Pass),

	("permissions.allow", Encode::Pass),

	("permissions.deny", Encode::Pass),

	("vscode.allowedHarnesses", Encode::Pass),

	("sandbox.userPolicy.network.allowedHosts", Encode::Array),

	("sandbox.userPolicy.filesystem.readwritePaths", Encode::Array),

	("sandbox.userPolicy.filesystem.readonlyPaths", Encode::Array),

	("sandbox.userPolicy.filesystem.deniedPaths", Encode::Array),

	("autoTier", Encode::Pass),

	("fusionTier", Encode::Pass),

	("enabledPlugins", Encode::Object),

	("strictKnownMarketplaces", Encode::Array),

	("allowedMcpServers", Encode::Array),

	("deniedMcpServers", Encode::Array),

	("extraKnownMarketplaces", Encode::ExtraMarketplaces),

	("telemetry.resourceAttributes", Encode::StringMap),

	("telemetry.headers", Encode::StringMap),
];

use super::Encode::ContractEncode as Encode;
