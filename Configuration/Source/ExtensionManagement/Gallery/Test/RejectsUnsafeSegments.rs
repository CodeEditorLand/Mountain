//! # LibraryMountain::ExtensionManagement::Gallery::Test::RejectsUnsafeSegments: RejectsUnsafeSegments


	/// Path separators, dot segments and reserved characters never reach a URL
	/// path or cache filename.
	#[test]
	fn rejects_unsafe_segments() {
		assert!(Is_Safe_Segment::Fn("publisher"));

		assert!(Is_Safe_Segment::Fn("my-ext.v2"));

		assert!(Is_Safe_Segment::Fn("1.2.3-beta+build"));

		assert!(!Is_Safe_Segment::Fn(""));

		assert!(!Is_Safe_Segment::Fn(".."));

		assert!(!Is_Safe_Segment::Fn("../evil"));

		assert!(!Is_Safe_Segment::Fn("a/b"));

		assert!(!Is_Safe_Segment::Fn("a\\b"));

		assert!(!Is_Safe_Segment::Fn("a b"));
	}

use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;
