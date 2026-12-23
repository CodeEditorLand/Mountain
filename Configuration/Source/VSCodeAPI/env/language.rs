//! # VSCodeAPI::env::language: the env.language tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/env/language`.
//! - `SURFACE`: `VSCodeAPI/env/language`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: validates Args as JSON and
//!   returns the resolved UI language from
//!   `EnvironmentProvider::ResolveLanguage` (`VSCODE_NLS_CONFIG`/`VSLANG`/
//!   `LC_ALL`/`LANG`, normalized, default `en`).
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - Does not read the `locale` configuration setting (the synchronous tile has
//!   no environment); the ext-host `env.language` comes from the init-data
//!   `environment.appLanguage`, which uses the full `GetLanguage` resolution.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:462,1090.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/env/language";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/env/language";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/ProcessManagement/InitializationData.rs:462 window configuration resolves appLanguage via EnvironmentProvider::ResolveLanguage",
	"Configuration/Source/ProcessManagement/InitializationData.rs:1090 environment appLanguage resolves through Environment::Values::GetLanguage",
];

/// The pure decision for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!(
		crate::Environment::MountainEnvironment::EnvironmentProvider::ResolveLanguage(
			None
		)
	)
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
