//! # LibraryMountain::Binary::Host::Debug::WebKitServer::EvalJS: renderer eval
//!
//! ## Contract
//!
//! - `Fn(<WindowOpt>, <JS>) -> Result<Value, String>`: evaluates JavaScript in
//!   the renderer webview through `eval_with_callback` with a 5-second timeout
//!   and parses the result as JSON; returns an error string when the window is
//!   missing, the callback fails, the timeout expires or the result is not
//!   valid JSON.
//!
//! ## Limits
//!
//! - Serializes on a sync channel of capacity 1; no cancellation.

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tauri::{WebviewWindow, Wry};

/// Evaluates JavaScript in the webview and returns the result as a
/// `serde_json::Value`.
///
/// Returns an error string when the window is missing, the eval callback
/// fails, the 5-second timeout expires, or the result is not valid JSON.
pub(super) fn Fn(
	window_opt:&Option<Arc<WebviewWindow<Wry>>>,

	js:&str,
) -> Result<Value, String> {
	let window = window_opt.as_ref().ok_or("debug server not initialized")?;

	let (tx, rx) = std::sync::mpsc::sync_channel(1);

	M!(window.eval_with_callback(js.to_string(), move |result| {
		let _ = tx.send(result);
	}) |> Text)?;

	let result_str = rx
		.recv_timeout(Duration::from_secs(5))
		.map_err(|_| "timeout waiting for eval result".to_string())?;

	M!(serde_json::from_str(&result_str) |> Text)
}
