//! # Providers::AsExternalUri::Tunnel::AddressOf: tunnel address reader

/// Reads `{ host, port }` from a tunnel address value.
pub(in super::super) fn Fn(Address:&Value) -> Option<(String, u16)> {
	let Host = Address.get("host").and_then(Value::as_str)?.to_string();

	let Port = Address.get("port").and_then(Value::as_u64)?;

	u16::try_from(Port).ok().map(|Port| (Host, Port))
}

use serde_json::Value;
