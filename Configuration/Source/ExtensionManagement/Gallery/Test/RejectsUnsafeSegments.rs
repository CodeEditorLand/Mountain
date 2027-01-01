//! # LibraryMountain::ExtensionManagement::Gallery::Test::RejectsUnsafeSegments: RejectsUnsafeSegments

/// Path separators, dot segments and reserved characters never reach a URL
/// path or cache filename.
#[test]
fn rejects_unsafe_segments() {

	assert!(Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(
		"publisher"
	));

	assert!(Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(
		"my-ext.v2"
	));

	assert!(Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(
		"1.2.3-beta+build"
	));

	assert!(!Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(""));

	assert!(!Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(".."));

	assert!(!Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment(
		"../evil"
	));

	assert!(!Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment("a/b"));

	assert!(!Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment("a\\b"));

	assert!(!Hosted::ExtensionCompatibility::Is_Safe_Registry_Segment("a b"));
}
