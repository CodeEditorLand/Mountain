//! # LibraryMountain::Binary::Host::SingleInstance::Forward::SendFailure: forward failure kind
//!
//! ## Contract
//!
//! - `Enum::Stale`: the primary is not listening or rejected the handshake; the
//!   lockfile may be replaced.
//! - `Enum::Busy`: the connection was accepted but no valid acknowledgement
//!   arrived in time. Callers must verify the recorded PID is still alive
//!   before treating this as a live primary; a dead PID means an unrelated
//!   process owns the recorded port and the lockfile is stale.
//!
//! ## Limits
//!
//! - Distinguishes only those two cases.

/// Why a forward attempt did not complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForwardSendFailure {

	/// The primary is not listening (or dropped the connection): the lockfile
	/// is stale and may be replaced.
	Stale,

	/// The connection was accepted but no valid acknowledgement arrived in
	/// time. Only a live recorded PID makes this a genuine busy primary; a
	/// dead PID means the port was recycled and the lockfile is stale.
	Busy,
}
