//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Target::Preferred_Platform: Preferred_Platform

/// Normalises a requested platform: an absent/`undefined` value becomes the
/// host platform, an unsafe value falls back to the host, and a concrete value
/// is lowercased to match the registry's keys.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Wanted:&str) -> String {
	Hosted::ExtensionCompatibility::Preferred_Platform(Wanted)
}
