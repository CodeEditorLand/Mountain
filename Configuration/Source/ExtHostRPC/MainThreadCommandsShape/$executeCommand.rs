//! # ExtHostRPC::MainThreadCommandsShape::executeCommand: the RPC dispatch tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand`.
//! - `SURFACE`: `ExtHostRPC/MainThreadCommandsShape/$executeCommand`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>` (under `Water_Generated`):
//!   validates `Args` as JSON and delegates to
//!   `RPC::Family::Resolve("MainThreadCommandsShape", "$executeCommand")`,
//!   which classifies the surface through `RPC::Dispatch::Resolve_Method` and
//!   renders the outcome as JSON (`surface` is the method surface,
//!   `handlerSurface` the shape handler surface, plus
//!   `tile`/`provider`/`state`/`dispatch`, or `Gap`/`Discard` with their
//!   reason).
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`; `Args` is not
//!   read because the decision comes from the generated tables.
//!
//! ## Limits
//!
//! - Pure classification only: it executes no handler and builds no payload.
//! - `Resolve` and `Tile` exist only with `Water_Generated` (the generated
//!   dispatch tables and `RPC::Dispatch` are gated by the same feature).
//!
//! Because: borrowed from `Configuration/Source/RPC/Dispatch.rs:75`
//! (`Resolve_Method`) and the generated dispatch row
//! `Configuration/Generated/Water/RPC.rs:4965`
//! (`ExtHostRPC/MainThreadCommandsShape/$executeCommand`).

/// Tile id.
pub const TILE:&str =
	"Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand";

/// Matched VS Code surface.
pub const SURFACE:&str = "ExtHostRPC/MainThreadCommandsShape/$executeCommand";

/// Match kind.
pub const MATCH:&str = "exact";

/// Shape segment after `ExtHostRPC/`.
pub const SHAPE:&str = "MainThreadCommandsShape";

/// Method segment.
pub const METHOD:&str = "$executeCommand";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/RPC/Dispatch.rs:75 Resolve_Method(Shape, Method) -> Outcome",
	"Configuration/Generated/Water/RPC.rs:4965 Dispatch row ExtHostRPC/MainThreadCommandsShape/$executeCommand",
];

/// Classifies the surface through the generated dispatch tables.
///
/// # Errors
///
/// Returns `Invalid_Args:` when `Args` is not valid JSON (the value is not
/// used, but a malformed call still refuses).
#[cfg(feature = "Water_Generated")]
pub fn Resolve(Args:&str) -> Result<String, String> {
	serde_json::from_str::<serde_json::Value>(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(crate::RPC::Family::Resolve(SHAPE, METHOD))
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
