//! # LibraryMountain::ExtensionManagement::Gallery::Test::PrefersRequestedPlatformThenUniversal: PrefersRequestedPlatformThenUniversal

/// The exact platform wins, universal is the fallback, other platforms
/// lose.
#[test]
fn prefers_requested_platform_then_universal() {

	assert_eq!(
		Hosted::ExtensionCompatibility::Platform_Rank("win32-x64", "win32-x64"),

		0
	);

	assert_eq!(
		Hosted::ExtensionCompatibility::Platform_Rank("universal", "win32-x64"),

		1
	);

	assert_eq!(
		Hosted::ExtensionCompatibility::Platform_Rank("linux-x64", "win32-x64"),

		2
	);
}
