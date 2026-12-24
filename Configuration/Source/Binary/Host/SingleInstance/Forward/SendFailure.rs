//! # LibraryMountain::Binary::Host::SingleInstance::Forward::SendFailure: forward failure kind
//!
//! ## Contract
//!
//! - `Enum::Stale`: the primary is not listening or rejected the handshake; the
//!   lockfile may be replaced.
//! - `Enum::Busy`: the primary accepted the connection but did not acknowledge
//!   in time; its lockfile must not be replaced.
//!
//! ## Limits
//!
//! - Distinguishes only those two cases.

/// Why a forward attempt did not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {
	/// The primary is not listening (or dropped the connection): the lockfile
	/// is stale and may be replaced.
	Stale,

	/// The primary accepted the connection but did not acknowledge in time:
	/// it is alive, so its lockfile must not be replaced.
	Busy,
}
