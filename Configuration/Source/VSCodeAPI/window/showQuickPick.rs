//! # VSCodeAPI::window::showQuickPick: the window.showQuickPick tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/showQuickPick`.
//! - `SURFACE`: `VSCodeAPI/window/showQuickPick`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   UserInterface:ShowQuickPick instruction with items and options.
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
//! 121-172.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/showQuickPick";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/showQuickPick";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:121 showQuickPick builds items and options and calls provider.ShowQuickPick",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:166 provider.ShowQuickPick(items, options)",
];

/// The provider symbol the instruction targets.
pub const PROVIDER:&str = "UserInterface:ShowQuickPick";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (Items, Options) = match &Parsed {
		Value::Array(Items) => {
			(
				Items.first().cloned().unwrap_or(Value::Null),
				Items.get(1).cloned().unwrap_or(Value::Null),
			)
		},

		Value::Object(Map) => {
			(
				Map.get("items").cloned().unwrap_or(Value::Null),
				Map.get("options").cloned().unwrap_or(Value::Null),
			)
		},

		_ => (Value::Null, Value::Null),
	};

	Ok(json!({
		"items":Items,
		"options":Options,
		"provider":PROVIDER,
	})
	.to_string())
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
