//! # LibraryMountain::Vine::Client::Connection::CheckSideCarHealth: sidecar health check
//!
//! ## Contract
//!
//! - `Fn(&str) -> Result<bool, VineError>`: delegates to
//!   `Vine::Client::Connection::CheckSideCarHealth::Fn`; `true` for a ready
//!   connection, `false` for a degraded one and
//!   `Err(VineError::ClientNotConnected)` when absent.
//! - Refuses nothing locally: returns the canonical `VineError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not evaluate health locally; the canonical Vine crate owns the
//!   metadata, failure budget and connection state.
//! - Does not treat idleness as failure; the canonical crate decides health
//!   from `IsHealthy` and the failure budget only.

/// Checks the named sidecar's connection health by delegating to the canonical
/// Vine client.
///
/// # Errors
///
/// Returns `VineError` from `Vine::Client::Connection::CheckSideCarHealth::Fn`,
/// including `VineError::ClientNotConnected` when no metadata entry exists.
pub fn Fn(SideCarIdentifier:&str) -> Result<bool, VineError> {

	Vine::Client::Connection::CheckSideCarHealth::Fn(SideCarIdentifier)
}

use Vine::Error::VineError::Enum as VineError;
