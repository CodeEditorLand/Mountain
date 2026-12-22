//! # VSCodeAPI::commands::getCommands: the commands.getCommands tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/commands/getCommands`.
//! - `SURFACE`: `VSCodeAPI/commands/getCommands`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: validates `Args` as JSON and
//!   returns the list instruction `{"provider":"Command:GetCommands"}`;
//!   argument payloads are ignored because `getCommands` takes no parameters.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not call `Executor::GetAllCommands`; the
//!   caller owns `RunTime.Environment` and performs the read.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs:
//! 268` (`Command.GetAll` returns `provider.GetAllCommands()`),
//! `Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs:
//! 439` (`getCommands` returns `provider.GetAllCommands()`) and
//! `Configuration/Source/RPC/CocoonService/GenericRequest/Commands/
//! GetCommands.rs:22` (`Fn` calls `Environment.GetAllCommands()`).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/commands/getCommands";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/commands/getCommands";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 3] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs:268 Command.GetAll returns provider.GetAllCommands",
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs:439 getCommands returns provider.GetAllCommands",
	"Configuration/Source/RPC/CocoonService/GenericRequest/Commands/GetCommands.rs:22 Fn calls Environment.GetAllCommands",
];

/// The provider symbol the list instruction targets.
pub const PROVIDER:&str = "Command:GetCommands";

/// The pure command-list instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!({ "provider":PROVIDER }).to_string())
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
