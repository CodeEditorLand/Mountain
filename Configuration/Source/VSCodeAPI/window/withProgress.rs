//! # VSCodeAPI::window::withProgress: the window.withProgress tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/withProgress`.
//! - `SURFACE`: `VSCodeAPI/window/withProgress`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   UserInterface:WithProgress instruction with title, location and
//!   cancellable.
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
//! 396-435.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/withProgress";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/withProgress";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:396 withProgress opens a progress entry and returns its id",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/UserInterface.rs:401 reads title, location and cancellable from options",
];

/// The provider symbol the instruction targets.
pub const PROVIDER:&str = "UserInterface:WithProgress";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let Options = match &Parsed {
		Value::Array(Items) => {
			Items.first().cloned().unwrap_or_else(|| json!({}))
		},

		Value::Object(Map) => {
			Map.get("options").cloned().unwrap_or_else(|| json!({}))
		},

		_ => json!({}),
	};

	let Title =
		Options.get("title").and_then(Value::as_str).unwrap_or("").to_string();

	let Location =
		Options.get("location").cloned().unwrap_or(json!("notification"));

	let Cancellable =
		Options.get("cancellable").and_then(Value::as_bool).unwrap_or(false);

	Ok(json!({
		"cancellable":Cancellable,
		"location":Location,
		"provider":PROVIDER,
		"title":Title,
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
