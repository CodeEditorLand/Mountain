//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::Request: `github:request`

/// Executes one GitHub API request message for a live lease.
pub async fn Fn(Arguments: &[Value]) -> Result<Value, String> {
	super::Service::Request(Arguments).await
}

use serde_json::Value;
