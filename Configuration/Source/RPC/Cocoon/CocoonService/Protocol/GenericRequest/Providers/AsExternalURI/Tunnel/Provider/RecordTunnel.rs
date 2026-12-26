//! # Providers::AsExternalURI::Tunnel::RecordTunnel: tunnel descriptor recorder

/// Stores a tunnel descriptor in `Services.Tunnels` keyed the same way
/// `openTunnel` keys it (`<host>:<port>` of the remote address, falling back
/// to the local address).
pub fn Fn(Environment:&MountainEnvironment, Tunnel:&Value) {
	let Key = Tunnel
		.get("remoteAddress")
		.and_then(super::super::Address::AddressOf::Fn)
		.or_else(|| super::super::Address::LocalAddressOf::Fn(Tunnel))
		.map(|(Host, Port)| format!("{}:{}", Host, Port));

	if let Some(Key) = Key {
		crate::MainThreadWriteSync!(
			Environment.ApplicationState.Feature.MainThread.Services.Tunnels,
			Insert(Key, Tunnel.clone())
		);
	}
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
