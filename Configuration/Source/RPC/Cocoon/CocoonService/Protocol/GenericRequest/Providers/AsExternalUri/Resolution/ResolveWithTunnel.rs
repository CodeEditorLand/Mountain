//! # Providers::AsExternalUri::Resolution::ResolveWithTunnel: resolve with on-demand tunnel
//!
//! ## Contract
//!
//! - `Fn(URI, Environment) -> Result<Url, String>`: resolves through
//!   `Resolution::Resolve::Fn`; when it reports `TunnelUnavailable`, the tunnel
//!   provider is active and the URI is loopback, it sends `tunnel.forwardPort`
//!   to the provider's sidecar, records the returned tunnel descriptor and
//!   rewrites the URI to the tunnel's local address.
//! - Refuses a provider error string, a missing `localAddress` or a transport
//!   failure with an explicit error.

use serde_json::{Value, json};
use url::Url;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::super::Tunnel;

/// Resolves `URI`, opening a tunnel on demand through the extension tunnel
/// provider when the URI is a loopback remote address and no tunnel exists.
///
/// # Errors
///
/// Returns the `Resolve` refusal, a `TunnelProviderError:<message>` string from
/// the extension tunnel provider, `TunnelAddressInvalid:<host>:<port>` when the
/// returned tunnel has no usable local address, or the transport failure text.
pub async fn Fn(
	URI:&Url,

	Environment:&MountainEnvironment,
) -> Result<Url, String> {
	match super::Resolve::Fn(URI, Environment) {
		Ok(Resolved) => Ok(Resolved),

		Err(Reason) => {
			if !Tunnel::TunnelProviderActive::Fn(Environment) {
				return Err(Reason);
			}

			let Host = URI.host_str().unwrap_or("").to_string();

			let Some(Port) = URI.port_or_known_default() else {
				return Err(Reason);
			};

			if !Tunnel::IsLoopback::Fn(&Host) {
				return Err(Reason);
			}

			let SideCar = Tunnel::TunnelProviderSideCar::Fn(Environment);

			let Payload = json!({
				"tunnelCreationOptions": {},
				"tunnelOptions": {
					"label": format!("Port {} ({})", Port, Host),
					"remoteAddress": { "host": Host, "port": Port },
				},
			});

			let Reply = crate::Vine::Client::Dispatch::SendRequest::Fn(
				&SideCar,
				"tunnel.forwardPort".to_string(),
				Payload,
				Tunnel::TunnelForwardTimeoutMilliseconds::Const,
			)
			.await
			.map_err(|Error| format!("{} ({})", Reason, Error))?;

			let TunnelValue = match &Reply {
				Value::String(Message) => {
					return Err(format!("TunnelProviderError:{}", Message));
				},

				Value::Object(Object) => {
					Object
						.get("tunnel")
						.cloned()
						.unwrap_or_else(|| Reply.clone())
				},

				_ => return Err(Reason),
			};

			let Some((LocalHost, LocalPort)) =
				Tunnel::LocalAddressOf::Fn(&TunnelValue)
			else {
				return Err(format!("TunnelAddressInvalid:{}:{}", Host, Port));
			};

			Tunnel::RecordTunnel::Fn(Environment, &TunnelValue);

			Tunnel::WithAuthority::Fn(URI, &LocalHost, LocalPort).ok_or_else(
				|| format!("TunnelAddressInvalid:{}:{}", Host, Port),
			)
		},
	}
}
