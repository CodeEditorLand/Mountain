//! Wire method: `nativeHost:getWebSocketConfig`.
//!
//! Returns Cocoon WS + Mountain Mist WS ports/secrets so the renderer
//! can establish direct WebSocket transports.

use FactoryMacro::T;
use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	use crate::ProcessManagement::CocoonManagement::{WSPort, WSSecretHex};

	let MountainPort = std::env::var("MountainWebSocketPort")
		.ok()
		.and_then(|P| P.parse::<u16>().ok())
		.unwrap_or(0);

	let MountainSecret =
		T!(std::env::var("MountainWebSocketSecret").ok() |> Default);

	Ok(json!({
		"port": WSPort(),
		"secret": WSSecretHex(),
		"mountainPort": MountainPort,
		"mountainSecret": MountainSecret,
	}))
}
