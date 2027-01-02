//! # LibraryMountain::Route::Dimension::Transport::From_Str: env parsing (canonical enum parser)

/// Parses the env spelling; delegates to the canonical enum From_Str.
pub fn Fn(Text: &str) -> Option<DimensionTransportEnum> {
	DimensionTransportEnum::From_Str(Text)
}

use super::Enum::DimensionTransportEnum;
