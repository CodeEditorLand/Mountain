//! # LibraryMountain::Vine::Client::ConnectToSideCar: connect to a sidecar
//!
//! ## Contract
//!
//! - `Fn(String, String) -> Result<(), VineError>`: delegates to
//!   `Vine::Client::ConnectToSideCar::Fn`, which retries with exponential
//!   back-off and initializes the per-connection metadata on success.
//! - Refuses nothing locally: returns the canonical `VineError` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not implement endpoint parsing, single-flight serialization, retry
//!   budgets or metadata updates; the canonical Vine crate owns them.

use Vine::Error::VineError;

/// Establishes a gRPC connection to the named sidecar by delegating to the
/// canonical Vine client.
///
/// # Errors
///
/// Returns `VineError` from `Vine::Client::ConnectToSideCar::Fn`.
pub async fn Fn(
	SideCarIdentifier:String,

	Address:String,
) -> Result<(), VineError> {

	Vine::Client::ConnectToSideCar::Fn(SideCarIdentifier, Address).await
}
