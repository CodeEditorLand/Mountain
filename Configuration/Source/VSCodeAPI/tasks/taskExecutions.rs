//! # VSCodeAPI::tasks::taskExecutions: the tasks.taskExecutions tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/tasks/taskExecutions`.
//! - `SURFACE`: `VSCodeAPI/tasks/taskExecutions`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: validates Args as JSON and
//!   returns the Tasks:GetTaskExecutions read instruction.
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
//! Configuration/Source/ApplicationState/State/FeatureState/Tasks.rs:37-74.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/tasks/taskExecutions";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/tasks/taskExecutions";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/ApplicationState/State/FeatureState/Tasks.rs:37 ActiveExecutions maps run id to task definition",
	"Configuration/Source/ApplicationState/State/FeatureState/Tasks.rs:72 Get returns the stored definition for a run id",
];

/// The provider symbol the read instruction targets.
pub const PROVIDER:&str = "Tasks:GetTaskExecutions";

/// The pure decision for one call.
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
