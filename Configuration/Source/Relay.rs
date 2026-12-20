//! # Mountain::Relay: the generic `Passthrough` relay tile (Cocoon / ExtHost)
//!
//! ## Contract
//!
//! - `TARGET`: `"cocoon-main"`, the Vine notification target that owns the
//!   extension host.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Handle(Surface, Args) -> Option<Result<String, String>>`: when the
//!   generated row for `Surface` has `Provider == "Passthrough"`, returns
//!   `Some(Ok(relay instruction))`:
//!   `{"provider":"Cocoon","via":"Vine","target":"cocoon-main","surface":
//!   Surface,"args":<parsed Args>}`; `None` when no generated row matches or
//!   the row is not `Passthrough` (manual tiles, the RPC family, `Native`,
//!   `Relay` and `Discard` rows keep their own owner).
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//! - `MUST` read the provider from `Generated::Index::Surfaces::SURFACES`,
//!   never a hand list.
//!
//! ## Limits
//!
//! - Pure instruction only: it does not send the Vine notification; the caller
//!   owns the runtime and the IPC transport.
//! - `Handle` is compiled only with `Water_Generated` (generated surface
//!   table); `TARGET`, `EVIDENCE` and `Relay` are unconditional.

/// The Vine notification target that owns the extension host.
pub const TARGET:&str = "cocoon-main";

/// Borrowed Mountain source rows for this tile family (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Vine/Client/SendNotification.rs:36 Fn(\"cocoon-main\", method, params) sends the Vine notification",

	"Configuration/Source/Track/Effect/CreateEffectForRequest/Utilities/Proxy.rs:35 ProxyCocoon forwards Target::Enum + method_suffix + params to the SideCar over IPC",
];

/// The pure relay instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Relay(Surface:&str, Args:&str) -> Result<String, String> {

	let Parsed:serde_json::Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	Ok(serde_json::json!({
		"args":Parsed,
		"provider":"Cocoon",
		"surface":Surface,
		"target":TARGET,
		"via":"Vine",
	})
	.to_string())
}

/// Relays a generated `Passthrough` surface to Cocoon, or `None` when the
/// surface is not a `Passthrough` row.
#[cfg(feature = "Water_Generated")]
pub fn Handle(Surface:&str, Args:&str) -> Option<Result<String, String>> {

	use crate::Generated::Index::Surfaces::SURFACES;

	let Row = SURFACES.iter().find(|Row| Row.Surface == Surface)?;

	if Row.Provider != "Passthrough" {
		return None;
	}

	Some(Relay(Surface, Args))
}
