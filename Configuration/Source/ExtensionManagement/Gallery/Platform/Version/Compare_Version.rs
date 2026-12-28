//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Compare_Version: Compare_Version

/// Compares two registry version strings (semver order: prerelease below the
/// matching release, numeric segments numerically, non-numeric lexically).
/// Delegates to `Hosted::ExtensionCompatibility::Compare_Version`, shared with
/// the scanner so duplicate-version selection uses one ordering.
pub(crate) fn Fn(Left:&str, Right:&str) -> Ordering {

	Hosted::ExtensionCompatibility::Compare_Version(Left, Right)
}

use std::cmp::Ordering;
