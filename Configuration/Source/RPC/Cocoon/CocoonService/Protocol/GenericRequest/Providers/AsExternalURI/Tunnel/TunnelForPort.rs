//! # Providers::AsExternalURI::Tunnel::TunnelForPort: existing tunnel lookup by port

/// Returns the existing tunnel entry whose local or remote port matches.
pub fn Fn(Environment:&MountainEnvironment, Port:u16) -> Option<Value> {

	for Tunnel in (&Environment.ApplicationState.Feature.MainThread.Services)
		.Tunnels
		.Values()

	{
		let Local = super::LocalAddressOf::Fn(&Tunnel);

		let Remote = Tunnel.get("remoteAddress").and_then(super::AddressOf::Fn);

		if Local
			.as_ref()
			.map(|(_, LocalPort)| *LocalPort == Port)
			.unwrap_or(false)

			|| Remote
				.as_ref()
				.map(|(_, RemotePort)| *RemotePort == Port)
				.unwrap_or(false)

		{
			return Some(Tunnel);
		}
	}

	None
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
