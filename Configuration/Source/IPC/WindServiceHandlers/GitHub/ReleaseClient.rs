//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::ReleaseClient: `github:releaseClient`

/// Drops one GitHub client lease.
pub fn Fn(Arguments:&[Value]) -> Result<Value, String> {

	super::Service::ReleaseClient(Arguments)
}

use serde_json::Value;
