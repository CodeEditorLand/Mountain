//! # Providers::AsExternalURI::Tunnel::TunnelProviderSideCar: tunnel-provider sidecar lookup

/// Returns the sidecar that owns the registered tunnel provider.
pub fn Fn(Environment: &MountainEnvironment) -> String {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("provider")
		.and_then(|Provider| {
			Provider
				.get("sidecar")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		})
		.unwrap_or_else(|| "cocoon-main".to_string())
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
