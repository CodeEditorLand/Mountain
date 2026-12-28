//! # LibraryMountain::Vine::Client::Connection::TryConnectSingle: single connection attempt
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <Endpoint>) -> Result<(), VineError>`: delegates
//!   to `Vine::Client::Connection::TryConnectSingle::Fn`, which parses the
//!   endpoint, builds and connects a tonic channel, tunes HTTP/2 windows (4 MB
//!   stream / 16 MB connection) unless `LAND_TONIC_TUNED=0`, pins codec limits
//!   to `Message::Const`, stores the client in `SIDECAR_CLIENTS` and, with
//!   `LAND_VINE_STREAMING=1` and the `multiplexer` feature, opens the streaming
//!   multiplexer (failure logged and tolerated).
//! - `MUST` tolerate a multiplexer open failure: the unary client stays in the
//!   pool.
//! - Refuses a malformed endpoint, channel build failure or connect failure
//!   with `VineError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - This wrapper adds no retry, deadline or local validation; one attempt
//!   only, owned by the Vine crate.
//! - Does not guarantee the multiplexer is open; unary remains the fallback,
//!   and without the `multiplexer` feature the flag only logs.

/// Connects once to a sidecar endpoint through the canonical Vine client.
///
/// # Errors
///
/// Returns the `VineError` from
/// `Vine::Client::Connection::TryConnectSingle::Fn` for a malformed endpoint, a
/// channel build failure or a connect failure.
pub async fn Fn(
	SideCarIdentifier:&str,

	Endpoint:&str,
) -> Result<(), VineError> {

	Vine::Client::Connection::TryConnectSingle::Fn(SideCarIdentifier, Endpoint)
		.await
}

use Vine::Error::VineError::Enum as VineError;
