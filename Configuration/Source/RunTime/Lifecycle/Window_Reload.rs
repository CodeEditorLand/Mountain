//! # LibraryMountain::RunTime::Lifecycle::Window_Reload: reload the renderer webview through the ordered lifecycle
//!
//! ## Contract
//!
//! - `Fn(&WebviewWindow<Wry>) -> Value`: runs `Flow::Window_Reload` through
//!   `Run`/`Machine`: records the `Quiesce` barrier, flushes every queued
//!   `Hosted::Persistence` store through `MementoStore::Flush_All`, evaluates
//!   `location.reload()` in the window, records `Start`, then records the
//!   `Restore` barrier; returns `{ "success": true }` either way (the
//!   historical best-effort command contract).
//! - A failed eval is logged and swallowed; a lifecycle refusal is logged and
//!   stops the flow without reporting an error to the caller.
//!
//! ## Limits
//!
//! - Does not await the renderer reload; Sky's boot/readiness gate
//!   (`CoordinateReadiness`) owns the restored workbench.

/// Runs the window-reload flow and returns the command's success envelope.
pub fn Fn(Window:&WebviewWindow<Wry>) -> Value {

	let mut Lifecycle = match Run::Begin(Flow::Window_Reload) {
		Ok(Run) => Run,

		Err(Error) => {
			dev_log!(
				"lifecycle",

				"warn: [WindowReload] lifecycle begin refused: {}",

				Error
			);

			return json!({ "success": true });
		},
	};

	if let Err(Error) = Lifecycle.Complete(Phase::Quiesce) {
		dev_log!(
			"lifecycle",

			"warn: [WindowReload] quiesce refused: {}",

			Error
		);

		return json!({ "success": true });
	}

	// Flush queued memento snapshots before the webview is replaced.
	MementoStore::Flush_All();

	if let Err(Error) = Lifecycle.Complete(Phase::Save_Persistence) {
		dev_log!(
			"lifecycle",

			"warn: [WindowReload] save-persistence refused: {}",

			Error
		);

		return json!({ "success": true });
	}

	// Drive the real webview reload so extensions, settings, and locale
	// changes take effect without restarting the process. Swallow the error -
	// VS Code's contract returns `{ success: true }` on best-effort reload and
	// extensions don't inspect it further.
	match Window.eval("location.reload()") {
		Err(Error) => {
			dev_log!(
				"commands",

				"warn: [Native Command] Reload Window eval failed: {}",

				Error
			);
		},

		Ok(_) => {},
	}

	if let Err(Error) = Lifecycle.Complete(Phase::Start) {
		dev_log!("lifecycle", "warn: [WindowReload] start refused: {}", Error);

		return json!({ "success": true });
	}

	// The next boot rehydrates the workbench; this phase records the boundary.
	if let Err(Error) = Lifecycle.Complete(Phase::Restore) {
		dev_log!(
			"lifecycle",

			"warn: [WindowReload] restore refused: {}",

			Error
		);
	}

	json!({ "success": true })
}

use serde_json::{Value, json};

use tauri::{WebviewWindow, Wry};

use crate::{ApplicationState::Internal::Persistence::MementoStore, dev_log};

use super::{Flow, Phase, Run};
