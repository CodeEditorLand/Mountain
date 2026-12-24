//! # Providers::AsExternalUri::Tunnel::LocalAddressOf: tunnel local-address reader

/// Resolves a tunnel's local address from an object or a URL/`host:port`
/// string.
pub fn Fn(Tunnel:&Value) -> Option<(String, u16)> {
	match Tunnel.get("localAddress") {
		Some(Value::Object(_)) => super::AddressOf::Fn(Tunnel.get("localAddress")?),

		Some(Value::String(Text)) => {
			let Trimmed = Text.trim();

			if Trimmed.is_empty() {
				return None;
			}

			let Parsed = if Trimmed.contains("://") {
				Url::parse(Trimmed).ok()?
			} else {
				Url::parse(&format!("http://{}", Trimmed)).ok()?
			};

			let Host = Parsed.host_str()?.to_string();

			let Port = Parsed.port_or_known_default()?;

			Some((Host, Port))
		},

		_ => None,
	}
}

use serde_json::Value;
use url::Url;
