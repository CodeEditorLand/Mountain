//! # LibraryMountain::IPC::WindServiceHandlers::GitHub::CredentialsGetToken: `githubCredentials:getToken`

/// Answers the access token of one authorized GitHub session, or `null` when
/// no matching session exists.
pub async fn Fn(
	Arguments: &[Value],

	Environment: &MountainEnvironment,
) -> Result<Value, String> {
	super::Service::GetTokenWire(Arguments, Environment).await
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
