//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::ResolveDefaultProfile: resolves the default profile from legacy shell settings, the configured default profile name and platform defaults
//!
//! Thin adapter over `Common::Terminal::Resolve::ResolveDefaultProfile`: the
//! one resolution owner in Common owns legacy-shell, configured-profile,
//! named-shell, platform-default and fallback precedence.

/// Resolves the default profile from legacy shell settings, the configured
/// default profile name and platform defaults.
pub fn Fn(
	Platform: &str,

	LegacyShell: Option<&str>,

	LegacyShellArgs: Option<&[String]>,

	DefaultProfileName: Option<&str>,

	Profiles: Option<&Value>,
) -> ResolvedProfile {
	Common::Terminal::Resolve::ResolveDefaultProfile(
		&super::super::Discovery::HostProbe::HostProbe,
		Common::Terminal::Platform::Parse(Platform),
		LegacyShell,
		LegacyShellArgs,
		DefaultProfileName,
		Profiles,
	)
}

use serde_json::Value;
use Common::Terminal::Resolve::Resolved as ResolvedProfile;
