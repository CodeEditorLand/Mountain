//! # LibraryMountain::Route::Dimension::Workbench::As_Str: env spelling (canonical enum method)

/// Spelling used in env and logs; delegates to the canonical enum As_Str.
pub fn Fn(Value: DimensionWorkbench) -> &'static str { Value.As_Str() }

use super::Enum::DimensionWorkbench;
