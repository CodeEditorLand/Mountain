//! # Mountain::Vine::Client::IsClientConnected
//!
//! ## What this is
//!
//! Checks whether a named sidecar has a live entry in the connection pool via
//! a cheap shared-map read (no RPC); lets boot-race callers know whether
//! `SendRequest` would short-circuit before paying serialization/lock cost.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pass-through to the canonical Vine crate.

/// Public entry point for this module.
pub fn Fn(SideCarIdentifier:&str) -> bool {
	::Vine::Client::IsClientConnected::Fn(SideCarIdentifier)
}
