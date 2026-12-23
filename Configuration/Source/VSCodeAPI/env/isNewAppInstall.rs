//! # VSCodeAPI::env::isNewAppInstall: the env.isNewAppInstall tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/env/isNewAppInstall`.
//! - `SURFACE`: `VSCodeAPI/env/isNewAppInstall`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: validates Args as JSON and
//!   returns the constant new-install flag false because the seeded
//!   `telemetryInfo.firstSessionDate` is older than the 24-hour window. This
//!   mirrors vanilla `extHost.api.impl.ts`, which computes the extension API
//!   `env.isNewAppInstall` from `initData.telemetryInfo.firstSessionDate`
//!   (install age under 24 hours; an unparsable date is false), not from
//!   `initData.environment.isNewAppInstall`.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not read live `telemetryInfo` or emit; the
//!   caller owns `RunTime.Environment` and performs the read.
//! - The init-data `firstSessionDate` is the fixed `FirstSessionDate` seed
//!   (2024-01-01T00:00:00.000Z), so the decision is deterministically false; a
//!   dynamic first-session date would require a live environment read.
//! - `InitData.environment.isNewAppInstall` is seeded dynamically from the
//!   global-storage marker (`InitializationData::IsNewAppInstallAt`), but the
//!   extension-host `env.isNewAppInstall` API this tile mirrors computes from
//!   `telemetryInfo.firstSessionDate`, which is the fixed 2024-01-01 seed. The
//!   two fields are intentionally distinct and do not share a policy helper.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/ProcessManagement/InitializationData.rs:121
//! (`FirstSessionDate` seed) and
//! Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.
//! api.impl.ts:465 (vanilla API derivation).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/env/isNewAppInstall";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/env/isNewAppInstall";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/ProcessManagement/InitializationData.rs:121 FirstSessionDate fixes telemetryInfo.firstSessionDate at the 2024-01-01 seed",
	"Configuration/Source/ProcessManagement/InitializationData.rs:1134 environment.isNewAppInstall is the separate storage-marker field, not the API value",
];

/// The pure decision for one call.
///
/// Returns the constant `false`: the extension API `env.isNewAppInstall` is
/// derived from `telemetryInfo.firstSessionDate` (the fixed 2024-01-01 seed),
/// which is older than the 24-hour install window.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {
	let _Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(json!(false).to_string())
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
