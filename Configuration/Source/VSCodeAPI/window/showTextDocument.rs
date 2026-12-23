//! # VSCodeAPI::window::showTextDocument: the window.showTextDocument tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/showTextDocument`.
//! - `SURFACE`: `VSCodeAPI/window/showTextDocument`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   sky://window/showTextDocument event instruction with the extracted URI.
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
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:
//! 108-144.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/showTextDocument";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/showTextDocument";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:108 showTextDocument sends sky://window/showTextDocument",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs:124 SendUserInterfaceRequest sky://window/showTextDocument",
];

/// The relay event emitted for the document.
pub const EVENT:&str = "sky://window/showTextDocument";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let URI = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("uri")
				.or_else(|| Map.get("0"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	let Text = URI
		.as_str()
		.map(str::to_string)
		.or_else(|| {
			URI.get("external")
				.or_else(|| URI.get("value"))
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.unwrap_or_default();

	Ok(json!({ "event":EVENT, "payload":{ "uri":Text } }).to_string())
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
