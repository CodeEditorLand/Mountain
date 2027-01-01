//! # LibraryMountain::Route::Dimension::Transport::From_Str: env parsing (canonical enum parser)

use super::Enum::DimensionTransportEnum;

/// Parses the env spelling; delegates to the canonical enum From_Str.
pub fn Fn(Text: &str) -> Option<DimensionTransportEnum> {
	DimensionTransportEnum::From_Str(Text)
}
