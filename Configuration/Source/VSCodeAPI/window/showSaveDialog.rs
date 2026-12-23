//! # VSCodeAPI::window::showSaveDialog: the window.showSaveDialog tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/showSaveDialog`.
//! - `SURFACE`: `VSCodeAPI/window/showSaveDialog`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   UserInterface:ShowSaveDialog instruction with the options argument.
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
//! Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:
//! 248-283.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/showSaveDialog";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/showSaveDialog";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:248 showSaveDialog deserializes options and calls provider.ShowSaveDialog",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:253 options read from Parameters.get(0)",
];

/// The provider symbol the instruction targets.
pub const PROVIDER:&str = "UserInterface:ShowSaveDialog";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Options = match &Parsed {
		Value::Array(Items) => Items.first().cloned().unwrap_or(Value::Null),

		Value::Object(Map) => {
			Map.get("options")
				.cloned()
				.or_else(|| Map.get("0").cloned())
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	Ok(json!({ "options":Options, "provider":PROVIDER }).to_string())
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
