//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::ResolveAutomationProfile: leaf
//!
//! Thin adapter over `Common::Terminal::Resolve::ResolveAutomationProfile`.

/// Resolves the automation profile, falling back to the default profile.
pub fn Fn(
	Automation:Option<&Value>,

	Default:&ResolvedProfile,
) -> ResolvedProfile {
	Common::Terminal::Resolve::ResolveAutomationProfile(Automation, Default)
}

use serde_json::Value;

use super::super::Types::ResolvedProfile::Struct as ResolvedProfile;
