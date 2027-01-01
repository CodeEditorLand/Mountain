//! # LibraryMountain::IPC::ReactorCoverage::Protocol::ExtHostMethod: ExtHost-side method row
//!
//! ## Contract
//!
//! - `Fn(command)` MUST be true when `command` resolves to a generated `Method`
//!   row whose `Side` is `ExtHost`.
//! - Returns `false` when the `Surface_Generated` feature is off.
//!
//! ## Limits
//!
//! - Read-only query; no allocation when the feature is off.

/// Whether `command` resolves to an ExtHost-side generated RPC method row.
pub fn Fn(command:&str) -> bool {

	#[cfg(feature = "Surface_Generated")]
	{
		super::Match::Method(command)
			.map(|row| row.Side == "ExtHost")
			.unwrap_or(false)
	}

	#[cfg(not(feature = "Surface_Generated"))]
	{
		let _ = command;

		false
	}
}
