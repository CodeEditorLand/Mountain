//! # Providers::AsExternalURI::Tunnel::NeedsTunnel: remote tunnel requirement check

/// Returns true when loopback addresses need a tunnel to be externally
/// reachable.
pub fn Fn(Environment:&MountainEnvironment) -> bool {
	if Hosted::Environment::Read::String("VSCODE_REMOTE_NAME")
		.filter(|Value| !Value.trim().is_empty())
		.is_some()
	{
		return true;
	}

	if super::TunnelProviderActive::Fn(Environment) {
		return true;
	}

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("remote")
		.is_some()
}

use crate::Environment::MountainEnvironment::MountainEnvironment;
