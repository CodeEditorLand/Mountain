//! # LibraryMountain::IPC::ReactorCoverage::Water::Gap: generated gap shape lookup
//!
//! ## Contract
//!
//! - `Fn(command)` MUST return `Some((Shape, Reason))` when `command` resolves
//!   to a generated Water `Gap` row, and `None` otherwise.
//! - Returns `None` when the `Surface_Generated` feature is off.
//!
//! ## Limits
//!
//! - Read-only query; gap rows record resolved shapes with no dispatch rows and
//!   do not add handlers or methods.

/// The `(Shape, Reason)` of the generated gap row for `command`, if any.
pub fn Fn(command:&str) -> Option<(&'static str, &'static str)> {
	#[cfg(feature = "Surface_Generated")]
	{
		super::Match::GapRow(command).map(|gap| (gap.Shape, gap.Reason))
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = command;

		None
	}
}
