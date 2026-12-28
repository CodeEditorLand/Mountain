//! # LibraryMountain::Binary::Host::SingleInstance::Startup::IsDisabled: opt-out predicate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when `MountainSingleInstance` is `0`, `off`, `false`,
//!   `disabled` or `no` (trimmed, case-insensitive).
//!
//! ## Limits
//!
//! - Reads the process environment only.

/// Whether single-instance is explicitly disabled in the process environment.
pub(super) fn Fn() -> bool {

	match Hosted::Environment::Read::String("MountainSingleInstance") {
		Some(Value) => {
			matches!(
				Value.trim().to_ascii_lowercase().as_str(),

				"0" | "off" | "false" | "disabled" | "no"
			)
		},

		None => false,
	}
}
