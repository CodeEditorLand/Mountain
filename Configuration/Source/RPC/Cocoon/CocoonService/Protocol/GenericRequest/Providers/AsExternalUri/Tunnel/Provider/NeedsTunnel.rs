//! # Providers::AsExternalUri::Tunnel::NeedsTunnel: remote tunnel requirement check

use crate::Environment::MountainEnvironment::MountainEnvironment;

/// Returns true when loopback addresses need a tunnel to be externally
/// reachable.
pub fn Fn(Environment:&MountainEnvironment) -> bool {
	let RemoteName = std::env::var("VSCODE_REMOTE_NAME")
		.ok()
		.filter(|Value| !Value.trim().is_empty());

	if RemoteName.is_some() {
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
