//! # LibraryMountain::Binary::Host::SingleInstance::Startup::ClaimOutcome: outcome of the startup single-instance claim
//!
//! ## Contract
//!
//! - `Enum::Primary(Guard::LockGuard)`: this process is the primary; the guard
//!   releases the lockfile on drop.
//! - `Enum::Secondary`: an existing primary accepted the forwarded arguments;
//!   exit cleanly.
//! - `Enum::Secondary_Wait(u16, Vec<PathBuf>)`: the primary accepted the
//!   forwarded arguments and this launcher was launched with `--Wait`; the port
//!   is the primary's loopback port and the paths are the markers the primary
//!   deletes when the opened window closes. The boot path waits on them
//!   (`SingleInstance::Wait::Wait`) before returning, so the launcher exits
//!   only when the files are closed (upstream `--wait`) or the primary port
//!   stops listening.
//! - `Enum::Bypass`: single-instance is bypassed; boot normally.
//!
//! ## Limits
//!
//! - Carries only the guard for the primary case and the wait markers for the
//!   forwarded wait case.

/// Outcome of the startup single-instance claim.
pub enum StartupClaimOutcome {
	/// This process is the primary; the guard releases the lockfile on drop.
	Primary(Guard),

	/// An existing primary accepted the forwarded arguments; exit cleanly.
	Secondary,

	/// An existing primary accepted a `--Wait` forwarded launch: its loopback
	/// port and the markers it deletes when the opened window closes.
	Secondary_Wait(u16, Vec<std::path::PathBuf>),

	/// Single-instance is bypassed (CLI query or explicit opt-out); boot
	/// normally.
	Bypass,
}

use crate::Binary::Host::SingleInstance::Lock::Guard::LockGuard as Guard;
