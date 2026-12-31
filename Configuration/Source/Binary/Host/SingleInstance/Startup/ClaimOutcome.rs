//! # LibraryMountain::Binary::Host::SingleInstance::Startup::ClaimOutcome: claim outcome
//!
//! ## Contract
//!
//! - `Enum::Primary(Guard::Struct)`: this process is the primary; the guard
//!   releases the lockfile on drop.
//! - `Enum::Secondary`: an existing primary accepted the forwarded arguments;
//!   exit cleanly.
//! - `Enum::Bypass`: single-instance is bypassed; boot normally.
//!
//! ## Limits
//!
//! - Carries only the guard for the primary case.

/// Outcome of the startup single-instance claim.
pub enum StartupClaimOutcome {
	/// This process is the primary; the guard releases the lockfile on drop.
	Primary(Guard),

	/// An existing primary accepted the forwarded arguments; exit cleanly.
	Secondary,

	/// Single-instance is bypassed (CLI query or explicit opt-out); boot
	/// normally.
	Bypass,
}

use crate::Binary::Host::SingleInstance::Lock::Guard::LockGuard as Guard;
