//! # Providers::AsExternalURI::Tunnel::RecordTunnel: tunnel descriptor recorder

/// Stores a tunnel descriptor in `Services.Tunnels` keyed by `<host>:<port>` of
/// its remote address, falling back to the local address. The key is the record
/// identity; `TunnelForPort` scans every stored value, and
/// `WorkspaceProvider::OpenTunnel` records its own minted `tunnel-<n>` ids in
/// the same registry.
pub fn Fn(Environment: &MountainEnvironment, Tunnel: &Value) {
	if let Some(Key) = Tunnel
		.get("remoteAddress")
		.and_then(super::super::Address::AddressOf::Fn)
		.or_else(|| super::super::Address::LocalAddressOf::Fn(Tunnel))
		.map(|(Host, Port)| format!("{}:{}", Host, Port))
	{
		crate::MainThreadWriteSync!(
			Environment.ApplicationState.Feature.MainThread.Services.Tunnels,
			Insert(Key, Tunnel.clone())
		);
	}
}

use serde_json::Value;

use crate::Environment::MountainEnvironment::MountainEnvironment;
