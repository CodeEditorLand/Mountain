//! # LibraryMountain::Route::Dimension::ExtensionHost::From_Str: env parsing (canonical enum parser)

use super::Enum::DimensionExtensionHost;

/// Parses the env spelling; delegates to the canonical enum From_Str.
pub fn Fn(Text: &str) -> Option<DimensionExtensionHost> {
	DimensionExtensionHost::From_Str(Text)
}
