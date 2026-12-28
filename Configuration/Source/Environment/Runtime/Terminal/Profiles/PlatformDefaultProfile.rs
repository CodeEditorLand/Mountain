//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::PlatformDefaultProfile: leaf
//!
//! Thin adapter over `Common::Terminal::Resolve::PlatformDefaultProfile`: the
//! registry owns the ordered default steps and fallbacks.

/// Returns the platform default shell profile.
pub fn Fn(Platform:&str) -> Option<ResolvedProfile> {
	Common::Terminal::Resolve::PlatformDefaultProfile(
		&super::super::Discovery::HostProbe::HostProbe,
		Common::Terminal::Platform::Parse(Platform),
	)
}

use super::super::Types::ResolvedProfile::Struct as ResolvedProfile;
