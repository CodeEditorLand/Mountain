//! # Providers::AsExternalURI::Tunnel::AddressOf: tunnel address reader

/// Reads `{ host, port }` from a tunnel address value.
pub(in super::super) fn Fn(Address:&Value) -> Option<(String, u16)> {

	let Host = M!(Address |> Key("host") |> Texted)?.to_string();

	u16::try_from(M!(Address |> Key("port") |> Numbered)?)
		.ok()
		.map(|Port| (Host, Port))
}

use serde_json::Value;
