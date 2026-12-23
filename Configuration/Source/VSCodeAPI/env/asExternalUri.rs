//! # VSCodeAPI::env::asExternalUri: the env.asExternalUri tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/env/asExternalUri`.
//! - `SURFACE`: `VSCodeAPI/env/asExternalUri`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses Args and echoes the
//!   first URI argument unchanged (JSON null when absent). This is the pure
//!   manual-tile decision only; it has no `MountainEnvironment`/tunnel state
//!   and does not rewrite loopback URIs.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not perform the provider call or emit; the
//!   caller owns `RunTime.Environment` and performs it.
//! - Echo-only compatibility path: unlike the live `Window.AsExternalUri`
//!   (MainThread `$asExternalUri`), the
//!   `env:asExternalUri`/`env:resolveExternalUri` IPC handler and the
//!   generic-request `asExternalUri` provider, this tile does not resolve
//!   through `ResolveWithTunnel` and returns the first URI argument (or its
//!   JSON-null placeholder) verbatim; a loopback URI that needs a tunnel is not
//!   rewritten here.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs:514.

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/env/asExternalUri";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/env/asExternalUri";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/WindowUI.rs:514 Window.AsExternalUri resolves through ResolveWithTunnel",
	"Configuration/Source/RPC/CocoonService/GenericRequest/Providers/AsExternalUri.rs:314 ResolveWithTunnel resolves the requested URI",
];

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

	Ok(URI.to_string())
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
