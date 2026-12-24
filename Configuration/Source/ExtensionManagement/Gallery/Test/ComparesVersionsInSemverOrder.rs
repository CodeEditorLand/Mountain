//! # LibraryMountain::ExtensionManagement::Gallery::Test::ComparesVersionsInSemverOrder: ComparesVersionsInSemverOrder

use std::cmp::Ordering;

use crate::ExtensionManagement::Gallery::Platform::Version::Compare_Version;


	/// Numeric cores compare numerically, prereleases sort below their release.
	#[test]
	fn compares_versions_in_semver_order() {
		assert_eq!(Compare_Version::Fn("1.10.0", "1.9.0"), Ordering::Greater);

		assert_eq!(Compare_Version::Fn("2.0.0", "2.0.0-beta"), Ordering::Greater);

		assert_eq!(
			Compare_Version::Fn("2.0.0-beta.2", "2.0.0-beta.10"),
			Ordering::Less
		);

		assert_eq!(Compare_Version::Fn("1.0.0", "1.0.0"), Ordering::Equal);
	}
