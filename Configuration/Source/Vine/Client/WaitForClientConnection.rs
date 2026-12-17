//! # Mountain::Vine::Client::WaitForClientConnection
//!
//! ## What this is
//!
//! Awaits Cocoon's gRPC connection without polling via
//! `Vine::Client::WaitForClientConnection`: `ConnectToSideCar` fires the
//! shared `Notify` on handshake; callers already connected return immediately.
//!
//! ## What it refuses
//!
//! - Waiting past `BudgetMilliseconds`: the timeout is the hard cap for the
//!   "Cocoon never starts" case.

/// Public entry point for this module.
pub async fn Fn(SideCarIdentifier:&str, BudgetMilliseconds:u64) -> bool {
	::Vine::Client::WaitForClientConnection::Fn(
		SideCarIdentifier,
		BudgetMilliseconds,
	)
	.await
}
