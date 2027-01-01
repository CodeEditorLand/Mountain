//! # LibraryMountain::Binary::Host::SingleInstance::Forward: loopback argv hand-off
//!
//! ## Contract
//!
//! - `Send::Fn(<Port>, <Token>, <Args>) -> Result<(),
//!   SendFailure::ForwardSendFailure>`: connects to the primary's loopback
//!   listener with a short timeout, writes one JSON line `{ token, args }`, and
//!   waits for the primary's `{ "ok": true }` reply.
//! - `SendFailure::ForwardSendFailure::Stale` means the primary is not
//!   listening or rejected the handshake (connect failure, reset, or `ok:
//!   false`): the caller may remove the stale lockfile.
//!   `SendFailure::ForwardSendFailure::Busy` means the primary accepted the
//!   connection but did not acknowledge in time: the caller must not replace
//!   its lockfile.
//! - `MUST NOT` block longer than the bounded timeouts below.
//!
//! ## Limits
//!
//! - Loopback only (`127.0.0.1`); the token is the only authentication and is
//!   stored in the per-user lockfile.
//! - Arguments cross as JSON strings, so non-Unicode `OsString` values are
//!   forwarded lossily (via the caller's `Absolutize` conversion).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Why a forward attempt did not complete.
pub mod SendFailure;

/// Send forwarded arguments to the primary and await acknowledgement.
pub mod Send;
