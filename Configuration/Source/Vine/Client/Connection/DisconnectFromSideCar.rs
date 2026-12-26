//! # LibraryMountain::Vine::Client::Connection::DisconnectFromSideCar: disconnect from a sidecar
//!
//! ## Contract
//!
//! - `Fn(String) -> Result<(), VineError>`: delegates to
//!   `Vine::Client::Connection::DisconnectFromSideCar::Fn`, which removes the
//!   sidecar from the connection pool and metadata tracker and closes its
//!   multiplexer.
//! - Refuses nothing locally: returns the canonical `VineError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not implement pool, metadata or multiplexer removal; the canonical
//!   Vine crate owns them.

/// Disconnects the named sidecar by delegating to the canonical Vine client.
///
/// # Errors
///
/// Returns `VineError` from
/// `Vine::Client::Connection::DisconnectFromSideCar::Fn`.
pub fn Fn(SideCarIdentifier:String) -> Result<(), VineError> {

	Vine::Client::Connection::DisconnectFromSideCar::Fn(SideCarIdentifier)
}

use Vine::Error::VineError::Enum as VineError;
