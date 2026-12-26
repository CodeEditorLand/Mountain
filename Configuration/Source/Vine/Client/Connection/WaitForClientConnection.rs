//! # LibraryMountain::Vine::Client::Connection::WaitForClientConnection: await handshake
//!
//! ## Contract
//!
//! - `Fn(<SideCarIdentifier>, <BudgetMilliseconds>) -> bool`: delegates to
//!   `Vine::Client::Connection::WaitForClientConnection::Fn`; returns `true`
//!   once the sidecar is connected and `false` on shutdown or budget expiry.
//! - `MUST` re-check `IsClientConnected` between `notified()` slices so a
//!   handshake that fired before registration is not missed.
//! - `MUST NOT` wait past `BudgetMilliseconds` or poll: waits are bounded
//!   `notified()` slices.
//!
//! ## Limits
//!
//! - `BudgetMilliseconds` is a hard cap; the boolean does not distinguish
//!   shutdown from timeout.

/// Waits for the sidecar connection; returns false on shutdown or timeout.
pub async fn Fn(SideCarIdentifier:&str, BudgetMilliseconds:u64) -> bool {

	Vine::Client::Connection::WaitForClientConnection::Fn(
		SideCarIdentifier,

		BudgetMilliseconds,
	)
	.await
}
