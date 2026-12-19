//! # Mountain::IPC::WindServiceHandlers::NativeHost::GetWebSocketConfig
//!
//! ## What this is
//!
//! Wire method `nativeHost:getWebSocketConfig`: returns Cocoon WS port/secret
//! (`WSPort`/`WSSecretHex`) and Mountain Mist WS port/secret (from
//! `MountainWebSocketPort`/`MountainWebSocketSecret`, defaults 0/empty) so the
//! renderer can establish direct WebSocket transports.
//!
//! ## What it refuses
//!
//! - Nothing locally: unparseable or missing env values fall back to defaults.

use serde_json::{Value, json};

pub async fn Fn() -> Result<Value, String> {
	use crate::ProcessManagement::CocoonManagement::{WSPort, WSSecretHex};

	let MountainPort = std::env::var("MountainWebSocketPort")
		.ok()
		.and_then(|P| P.parse::<u16>().ok())
		.unwrap_or(0);

	let MountainSecret =
		M!(std::env::var("MountainWebSocketSecret").ok() |> Default);

	Ok(json!({
		"mountainPort": MountainPort,
		"mountainSecret": MountainSecret,
		"port": WSPort(),
		"secret": WSSecretHex(),
	}))
}
