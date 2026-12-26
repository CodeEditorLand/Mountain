//! # LibraryMountain::Command::Bootstrap::Commands::VSCodeOpen::VSCodeOpenViewColumnFromPosition: view column mapping
//!
//! ## Contract
//!
//! - `Fn(i64) -> Option<i64>`: maps the ext-host 0-based `position`
//!   (`EditorGroupColumn`) to Mountain's 1-based view column (`-2` = `Beside`,
//!   `-1` = active group).
//!
//! ## Limits
//!
//! - Positions below `-2` (other than `-2`) map to `None`.

/// Maps the ext-host 0-based `position` (`EditorGroupColumn`) to Mountain's
/// 1-based view column (`-2` = `Beside`, `-1` = active group).
pub(in crate::Command::Bootstrap::Commands::VSCodeOpen) fn Fn(
	Position:i64,
) -> Option<i64> {

	if Position >= 0 {
		Some(Position + 1)
	} else if Position == -2 {
		Some(-2)
	} else {
		None
	}
}
