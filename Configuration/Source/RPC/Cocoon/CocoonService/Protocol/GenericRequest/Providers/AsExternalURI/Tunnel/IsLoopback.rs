//! # Providers::AsExternalURI::Tunnel::IsLoopback: loopback host-name predicate

/// Returns true for a loopback host name (`localhost`, `127.0.0.1`, `::1`).
pub fn Fn(Host:&str) -> bool {

	matches!(
		Host.trim_matches(|Character| Character == '[' || Character == ']')
			.to_ascii_lowercase()
			.as_str(),

		"localhost" | "127.0.0.1" | "::1"
	)
}
