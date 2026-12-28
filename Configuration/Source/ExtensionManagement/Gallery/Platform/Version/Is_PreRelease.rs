//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Is_PreRelease: Is_PreRelease

/// Whether a version string carries a semver pre-release suffix
/// (`1.2.3-beta.1`); build metadata (`+build`) does not count.
pub fn Fn(Version:&str) -> bool {

	Hosted::ExtensionCompatibility::Is_PreRelease(Version)
}
