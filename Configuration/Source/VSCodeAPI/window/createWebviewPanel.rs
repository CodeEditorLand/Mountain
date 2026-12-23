//! # VSCodeAPI::window::createWebviewPanel: the window.createWebviewPanel tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/window/createWebviewPanel`.
//! - `SURFACE`: `VSCodeAPI/window/createWebviewPanel`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and returns the
//!   sky://webview/create event instruction with Args as the payload.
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
//! Configuration/Source/Track/Effect/CreateEffectForRequest/Webview.rs:474-540.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/window/createWebviewPanel";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/window/createWebviewPanel";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Webview.rs:476 createWebviewPanel builds the panel payload",
	"Configuration/Source/RPC/CocoonService/GenericRequest/WindowDialogs/CreateWebviewPanel.rs:136 emits sky://webview/create",
];

/// The relay event emitted for the panel.
pub const EVENT:&str = "sky://webview/create";

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({ "event":EVENT, "payload":Parsed }).to_string())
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
