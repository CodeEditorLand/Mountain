//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Icons: `icons` explicit-unavailable leaf
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `err {"error":"unavailable: ...","kind":
//!   "unavailable"}` with the exact reason: Mountain keeps no Rust-side icon
//!   registry or codicon catalog. Codicons are a static font asset served
//!   from the workbench bundle and extension icons are manifest `icon` paths
//!   resolved in the renderer.
//!
//! ## Limits
//!
//! - Never synthesises an icon list. Real icon data is reachable through
//!   `extensions` (each scanned `ExtensionDescriptionStateDTO` carries its
//!   `icon` path) or through `eval` / CDP for the DOM and `document.fonts`
//!   (codicon font load state). Extension point: add a Rust icon registry
//!   under `ApplicationState` and replace this leaf with its snapshot.

/// Answers the `icons` form with an explicit `unavailable` error.
pub fn Fn() -> String {
	Reply::Err(Failure::New(
		"unavailable",
		"unavailable: Mountain has no Rust-side icon registry or codicon \
		 catalog; codicons are a static font asset served from the workbench \
		 bundle and extension icons are manifest `icon` paths resolved in the \
		 renderer. Use `extensions` for each extension's `icon` field, or \
		 `eval <js>` / CDP for DOM icons and `document.fonts` (codicon load \
		 state).",
	))
}

use super::super::super::Reply::{self, Failure};
