//! # LibraryMountain::Vine::Client::Connection::IsClientConnected: is a sidecar connected
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: delegates to
//!   `Vine::Client::Connection::IsClientConnected::Fn`, which returns false
//!   while the client is shutting down and otherwise reports whether the
//!   identifier is in the connection pool without an RPC.
//!
//! ## Limits
//!
//! - Nothing locally: pass-through to the canonical Vine crate, which owns the
//!   pool and shutdown checks.

/// Reports whether the named sidecar is connected by delegating to the
/// canonical Vine client.
pub fn Fn(SideCarIdentifier:&str) -> bool {

	Vine::Client::Connection::IsClientConnected::Fn(SideCarIdentifier)
}
