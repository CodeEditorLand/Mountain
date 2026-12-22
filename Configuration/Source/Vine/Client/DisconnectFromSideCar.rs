//! # LibraryMountain::Vine::Client::DisconnectFromSideCar: disconnect from a sidecar
//!
//! ## Contract
//!
//! - `Fn(String) -> Result<(), VineError>`: delegates to
//!   `Vine::Client::DisconnectFromSideCar::Fn`, which removes the sidecar from
//!   the connection pool and metadata tracker and closes its multiplexer.
//! - Refuses nothing locally: returns the canonical `VineError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not implement pool, metadata or multiplexer removal; the canonical
//!   Vine crate owns them.

use Vine::Error::VineError;

/// Disconnects the named sidecar by delegating to the canonical Vine client.
///
/// # Errors
///
/// Returns `VineError` from `Vine::Client::DisconnectFromSideCar::Fn`.
pub fn Fn(SideCarIdentifier:String) -> Result<(), VineError> {

	Vine::Client::DisconnectFromSideCar::Fn(SideCarIdentifier)
}
