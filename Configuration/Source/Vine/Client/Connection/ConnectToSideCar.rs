//! # LibraryMountain::Vine::Client::Connection::ConnectToSideCar: connect to a sidecar
//!
//! ## Contract
//!
//! - `Fn(String, String) -> Result<(), VineError>`: delegates to
//!   `Vine::Client::Connection::ConnectToSideCar::Fn`, which retries with
//!   exponential back-off and initializes the per-connection metadata on
//!   success.
//! - Refuses nothing locally: returns the canonical `VineError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not implement endpoint parsing, single-flight serialization, retry
//!   budgets or metadata updates; the canonical Vine crate owns them.

/// Establishes a gRPC connection to the named sidecar by delegating to the
/// canonical Vine client.
///
/// # Errors
///
/// Returns `VineError` from `Vine::Client::Connection::ConnectToSideCar::Fn`.
pub async fn Fn(
	SideCarIdentifier:String,

	Address:String,
) -> Result<(), VineError> {

	Vine::Client::Connection::ConnectToSideCar::Fn(SideCarIdentifier, Address)
		.await
}

use Vine::Error::VineError::Enum as VineError;
