//! # Providers::AsExternalURI::Resolution::Resolve: resolve against tunnel state
//!
//! ## Contract
//!
//! - `Fn(Parsed, Environment) -> Result<URL, String>`: rewrites a loopback URI
//!   through an existing tunnel entry, refuses a loopback URI that needs a
//!   tunnel (`Tunnel::NeedsTunnel`: a remote authority from
//!   `RemoteAuthority::Authority`, a registered tunnel provider, or a recorded
//!   remote tunnel service) with `TunnelUnavailable:<host>:<port>`, and leaves
//!   other URIs unchanged.
//! - Refuses an unusable matching tunnel address with
//!   `TunnelAddressInvalid:<host>:<port>`.

/// Resolves `Parsed` against the existing tunnel/remote state.
///
/// # Errors
///
/// Returns `TunnelUnavailable:<host>:<port>` when a loopback URI needs a tunnel
/// but no tunnel entry matches, and `TunnelAddressInvalid:<host>:<port>` when
/// the matching tunnel's local address cannot be applied.
pub fn Fn(
	Parsed:&Url,

	Environment:&MountainEnvironment,
) -> Result<Url, String> {

	let Host = Parsed.host_str().unwrap_or("").to_string();

	let Port = Parsed.port_or_known_default();

	if !(Tunnel::IsLoopback::Fn(&Host) && Port.is_some()) {
		return Ok(Parsed.clone());
	}

	let PortValue = Port.unwrap_or(0);

	match Tunnel::TunnelForPort::Fn(Environment, PortValue) {
		Some(TunnelValue) => {
			Tunnel::LocalAddressOf::Fn(&TunnelValue)
				.and_then(|(LocalHost, LocalPort)| {
					Tunnel::WithAuthority::Fn(Parsed, &LocalHost, LocalPort)
				})
				.ok_or_else(|| {
					format!("TunnelAddressInvalid:{}:{}", Host, PortValue)
				})
		},

		None => {
			if Tunnel::NeedsTunnel::Fn(Environment) {
				Err(format!("TunnelUnavailable:{}:{}", Host, PortValue))
			} else {
				Ok(Parsed.clone())
			}
		},
	}
}

use url::Url;

use crate::Environment::MountainEnvironment::MountainEnvironment;

use super::super::Tunnel;
