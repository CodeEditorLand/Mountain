//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::CredentialsResolveClient: `githubCredentials:resolveClient`

/// Resolves one GitHub authorization context into client endpoints and grant.
pub async fn Fn(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	super::Service::ResolveClientWire(Arguments, Environment).await
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
