//! # LibraryMountain::IPC::ReactorCoverage::Water::MountainDispatch: MainThread dispatch row
//!
//! ## Contract
//!
//! - `Fn(command)` MUST be true when `command` resolves to a `MainThread` Water
//!   method row that also has a generated `Dispatch_Method(Shape, Method)` row,
//!   or directly to a generated `Dispatch` row when no method row exists.
//! - An `ExtHost` method row MUST NOT be reported as a Mountain dispatch even
//!   if a dispatch surface spelling collides.
//! - Returns `false` when the `Surface_Generated` feature is off.
//!
//! ## Limits
//!
//! - Read-only query; the generated tables remain the single source of truth.

/// Whether `command` resolves to a generated MainThread dispatch row.
pub fn Fn(command:&str) -> bool {
	#[cfg(feature = "Surface_Generated")]
	{
		match super::Match::Method(command) {
			Some(row) => {
				row.Side == "MainThread"
					&& crate::Generated::RPC::Dispatch_Method(
						row.Shape, row.Method,
					)
					.is_some()
			},

			None => super::Match::DispatchRow(command).is_some(),
		}
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = command;

		false
	}
}
