//! # Providers::AsExternalUri::Tunnel::WithAuthority: URI authority rewriter

use url::Url;

/// Rewrites the parsed URI's host and port to the tunnel's local address.
pub fn Fn(Parsed:&Url, Host:&str, Port:u16) -> Option<Url> {
	let mut Resolved = Parsed.clone();

	let Formatted = if Host.contains(':') && !Host.starts_with('[') {
		format!("[{}]", Host)
	} else {
		Host.to_string()
	};

	Resolved.set_host(Some(&Formatted)).ok()?;

	Resolved.set_port(Some(Port)).ok()?;

	Some(Resolved)
}
