//! # LibraryMountain::Route::Dimension::Workbench::From_Str: env parsing (canonical enum parser)

use super::Enum::DimensionWorkbench;

/// Parses the env spelling; delegates to the canonical enum From_Str.
pub fn Fn(Text: &str) -> Option<DimensionWorkbench> {
	DimensionWorkbench::From_Str(Text)
}
