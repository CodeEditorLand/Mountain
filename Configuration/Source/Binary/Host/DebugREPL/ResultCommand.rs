//! # LibraryMountain::Binary::Host::DebugREPL::ResultCommand: CSP-safe eval result relay
//!
//! ## Contract
//!
//! - `DebugREPLResult(<id>, <payload>) -> Result<Value, String>`: Tauri command
//!   invoked by the injected `eval` script through
//!   `window.__TAURI_INTERNALS__.invoke("DebugREPLResult", { id, payload })`
//!   (or `window.__LAND_HOST__.Invoke("DebugREPLResult", { id, payload })`) on
//!   pages whose CSP blocks the localhost `fetch` fallback. Decodes `payload`
//!   with `Outcome::Decode` and completes `Callbacks` slot `id`; answers
//!   `{"accepted": true}`.
//! - `MUST` be registered in `Binary/Main/Entry/Window/Build.rs`
//!   `generate_handler![...]` only under `#[cfg(feature = "DebugREPL")]`
//!   (mechanism: the registration line there is feature-gated); this module
//!   itself is compiled only with the `DebugREPL` Cargo feature.
//! - Refuses a malformed payload as a normal decode error on the pending slot,
//!   never a panic (mechanism: `Outcome::Decode`).
//!
//! ## Limits
//!
//! - Accepts any id; an unknown or already-timed-out id is ignored by
//!   `Callbacks::Complete` (late/duplicate results are dropped).
//! - Debug-only privilege: reachable from the app's own WebView only when the
//!   `DebugREPL` feature is compiled and the command is registered; no product
//!   build registers it.

/// Completes a pending `eval` callback slot from the live WebView.
#[tauri::command]
pub fn DebugREPLResult(id:u64, payload:Value) -> Result<Value, String> {

	let Outcome = super::Outcome::Decode(&payload);

	super::Callbacks::Complete(id, Outcome);

	Ok(json!({ "accepted": true }))
}

use serde_json::{Value, json};
