//! # Providers::AsExternalURI::Tunnel::TunnelProviderActive: tunnel-provider activity check

/// Returns true when the extension host has an active tunnel provider.
pub fn Fn(Environment:&MountainEnvironment) -> bool {

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("active")
		.and_then(|Value| Value.as_bool())
		.unwrap_or(false)
}

use crate::Environment::MountainEnvironment::MountainEnvironment;
