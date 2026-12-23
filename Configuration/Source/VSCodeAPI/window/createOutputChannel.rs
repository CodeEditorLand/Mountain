//! # VSCodeAPI::window::createOutputChannel: the window.createOutputChannel tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/createOutputChannel`.
//! - `SURFACE`: `VSCodeAPI/window/createOutputChannel`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   sky://output/create event instruction with the channel name.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs:
//! 729-764.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/createOutputChannel";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/createOutputChannel";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs:730 createOutputChannel reads the channel name",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs:756 emits sky://output/create with id and name",
];

/// The relay event emitted for the channel.
pub const EVENT:&str = "sky://output/create";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Name = match &Parsed {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Map) => {
			Map.get("name").and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	};

	Ok(json!({ "event":EVENT, "payload":{ "name":Name } }).to_string())
}

/// Tile implementation of the generated `Surface` contract.
#[cfg(feature = "Water_Generated")]
pub struct Tile;

#[cfg(feature = "Water_Generated")]
impl crate::Generated::Index::Contract::Surface for Tile {
	const TILE:&'static str = self::TILE;

	const SURFACE:&'static str = self::SURFACE;

	fn Handle(&self, Args:&str) -> Result<String, String> { Resolve(Args) }
}
