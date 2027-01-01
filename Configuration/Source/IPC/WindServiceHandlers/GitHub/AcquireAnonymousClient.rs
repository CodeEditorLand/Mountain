//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::AcquireAnonymousClient: `github:acquireAnonymousClient`

/// Registers one anonymous GitHub client lease for the caller's `clientId`.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	super::Service::AcquireAnonymous(Arguments)
}

use serde_json::Value;
