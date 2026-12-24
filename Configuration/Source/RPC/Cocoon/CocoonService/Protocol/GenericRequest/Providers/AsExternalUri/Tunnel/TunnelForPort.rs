//! # Providers::AsExternalUri::Tunnel::TunnelForPort: existing tunnel lookup by port

/// Returns the existing tunnel entry whose local or remote port matches.
pub fn Fn(
	Environment:&MountainEnvironment,

	Port:u16,
) -> Option<Value> {
	let Services = &Environment.ApplicationState.Feature.MainThread.Services;

	for Tunnel in Services.Tunnels.Values() {
		let Local = super::LocalAddressOf::Fn(&Tunnel);

		let Remote = Tunnel.get("remoteAddress").and_then(super::AddressOf::Fn);

		let LocalMatches = Local
			.as_ref()
			.map(|(_, LocalPort)| *LocalPort == Port)
			.unwrap_or(false);

		let RemoteMatches = Remote
			.as_ref()
			.map(|(_, RemotePort)| *RemotePort == Port)
			.unwrap_or(false);

		if LocalMatches || RemoteMatches {
			return Some(Tunnel);
		}
	}

	None
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
