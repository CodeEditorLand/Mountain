//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Is_Engine_Compatible_At: Is_Engine_Compatible_At

/// `Is_Engine_Compatible` with a product date for `notBefore` engine suffixes.
pub fn Fn(
	Engines:&Value,

	ProductVersion:&str,

	ProductDate:Option<&str>,
) -> bool {

	Hosted::ExtensionCompatibility::Is_Engine_Compatible_At(
		Engines,

		ProductVersion,

		ProductDate,
	)
}

use serde_json::Value;
