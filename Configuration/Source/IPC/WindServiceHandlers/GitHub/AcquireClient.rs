//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::AcquireClient: `github:acquireClient`

/// Resolves the caller's authorization through the authentication owner and
/// registers one account GitHub client lease.
pub async fn Fn(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	super::Service::AcquireClient(Arguments, Environment).await
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
