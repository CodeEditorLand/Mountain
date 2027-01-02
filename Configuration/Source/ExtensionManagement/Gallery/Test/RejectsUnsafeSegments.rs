//! # LibraryMountain::ExtensionManagement::Gallery::Test::RejectsUnsafeSegments: RejectsUnsafeSegments

/// Path separators, dot segments and reserved characters never reach a URL
/// path or cache filename.
#[test]
fn rejects_unsafe_segments() {
	assert!(Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(
		"publisher"
	));

	assert!(Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(
		"my-ext.v2"
	));

	assert!(Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(
		"1.2.3-beta+build"
	));

	assert!(!Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(""));

	assert!(!Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(".."));

	assert!(!Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(
		"../evil"
	));

	assert!(!Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn("a/b"));

	assert!(!Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn("a\\b"));

	assert!(!Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn("a b"));
}
