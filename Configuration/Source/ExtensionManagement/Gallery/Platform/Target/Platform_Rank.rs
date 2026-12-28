//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Platform_Rank: Platform_Rank

/// Orders a version's platform row: exact match first, universal second, other
/// platforms last.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Platform:&str, Wanted:&str) -> u8 {
	Hosted::ExtensionCompatibility::Platform_Rank(Platform, Wanted)
}
