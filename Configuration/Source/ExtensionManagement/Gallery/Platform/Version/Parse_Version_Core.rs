//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Parse_Version_Core: Parse_Version_Core

/// Parses the numeric `major.minor.patch` core of one version string.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Version:&str,
) -> Option<(u64, u64, u64)> {

	Hosted::ExtensionCompatibility::Parse_Version_Core(Version)
}
