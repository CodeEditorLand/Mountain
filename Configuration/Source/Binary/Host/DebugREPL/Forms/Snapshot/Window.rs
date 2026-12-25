//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Window: `window` snapshot
//!
//! ## Contract
//!
//! - `Fn() -> String`: answers `ok {"state":<WindowStateDTO>,"count":N,
//!   "windows":[{"label","title","url","visible","focused","maximized",
//!   "minimized","fullscreen","inner_size":{"width","height"}?,
//!   "outer_position":{"x","y"}?},...]}` where `state` is
//!   `Workspace.GetWindowState()` and each entry is a live Tauri
//!   `WebviewWindow` from the captured handle (sorted by label).
//! - Refuses a missing handle or unmanaged `ApplicationState` with
//!   `not_ready`.
//!
//! ## Limits
//!
//! - Tauri getter failures degrade to `false`/empty strings/`null` sizes; no
//!   error is raised for a window that vanished mid-snapshot.
//! - The DTO flags come from `ApplicationState`; they can lag the live window
//!   flags shown per window.

/// Answers the `window` form.
pub fn Fn() -> String {
	let State = match super::StateOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	let Handle = match super::HandleOf() {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	use tauri::Manager;

	let StateWindow =
		serde_json::to_value(State.Workspace.GetWindowState()).unwrap_or(Value::Null);

	let mut Windows:Vec<Value> = Vec::new();

	for (Label, Window) in Handle.webview_windows() {
		Windows.push(json!({
			"label": Label,
			"title": Window.title().unwrap_or_default(),
			"url": Window.url().map(|Each| Each.to_string()).unwrap_or_default(),
			"visible": Window.is_visible().unwrap_or(false),
			"focused": Window.is_focused().unwrap_or(false),
			"maximized": Window.is_maximized().unwrap_or(false),
			"minimized": Window.is_minimized().unwrap_or(false),
			"fullscreen": Window.is_fullscreen().unwrap_or(false),
			"inner_size": Window.inner_size().ok().map(|Each| json!({
				"width": Each.width,
				"height": Each.height,
			})),
			"outer_position": Window.outer_position().ok().map(|Each| json!({
				"x": Each.x,
				"y": Each.y,
			})),
		}));
	}

	Windows.sort_by(|A, B| {
		A.get("label")
			.and_then(Value::as_str)
			.cmp(&B.get("label").and_then(Value::as_str))
	});

	Reply::Ok(json!({
		"state": StateWindow,
		"count": Windows.len(),
		"windows": Windows,
	}))
}

use serde_json::{Value, json};

use super::super::super::Reply;
