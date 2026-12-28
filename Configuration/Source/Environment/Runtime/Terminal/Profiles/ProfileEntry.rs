//! # LibraryMountain::Environment::Runtime::Terminal::Profiles::ProfileEntry: leaf
//!
//! Thin adapter over `Common::Terminal::Resolve::ProfileEntry`.

/// Reads one named entry from `terminal.integrated.profiles.<platform>`.
pub(crate) fn Fn(
	Profiles:Option<&Value>,

	Name:&str,
) -> Option<ResolvedProfile> {
	Common::Terminal::Resolve::ProfileEntry(Profiles, Name)
}

use serde_json::Value;

use super::super::Types::ResolvedProfile::Struct as ResolvedProfile;
