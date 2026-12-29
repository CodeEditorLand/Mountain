//! # LibraryMountain::IPC::ReactorCoverage::Water::MountainMethod: MainThread-side method row
//!
//! ## Contract
//!
//! - `Fn(command)` MUST be true when `command` resolves to a generated Water
//!   `Method` row whose `Side` is `MainThread`.
//! - Returns `false` when the `Surface_Generated` feature is off.
//!
//! ## Limits
//!
//! - Read-only query; a `MainThread` row without a dispatch row is reported as
//!   a gap by the rule table rather than executed.

/// Whether `command` resolves to a MainThread-side Water method row.
pub fn Fn(command:&str) -> bool {
	#[cfg(feature = "Surface_Generated")]
	{
		super::Match::Method(command)
			.map(|row| row.Side == "MainThread")
			.unwrap_or(false)
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = command;

		false
	}
}
