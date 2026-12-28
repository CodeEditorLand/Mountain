//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Engine_Range_Allows_At: Engine_Range_Allows_At

/// `Engine_Range_Allows` with a product date for the `notBefore` suffix check.
pub fn Fn(Range:&str, ProductVersion:&str, ProductDate:Option<&str>) -> bool {

	Hosted::ExtensionCompatibility::Engine_Range_Allows_At(
		Range,

		ProductVersion,

		ProductDate,
	)
}
