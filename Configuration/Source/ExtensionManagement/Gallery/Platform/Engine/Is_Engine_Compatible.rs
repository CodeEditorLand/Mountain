//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Is_Engine_Compatible: Is_Engine_Compatible

/// Whether a manifest's `engines` object accepts `ProductVersion`. An empty
/// product version or a missing `engines.vscode` is treated as compatible so
/// callers that do not know the product version never drop entries.
pub fn Fn(Engines:&Value, ProductVersion:&str) -> bool {

	Hosted::ExtensionCompatibility::Is_Engine_Compatible(
		Engines,

		ProductVersion,
	)
}

use serde_json::Value;
