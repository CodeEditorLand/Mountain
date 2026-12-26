//! # LibraryMountain::Command::Bootstrap::Commands::CommandReloadWindow: reload-window command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: evaluates
//!   `location.reload()` in the window and returns `{ "success": true }` either
//!   way.
//! - Refuses nothing: a failed eval is logged and swallowed (mechanism:
//!   best-effort `match`).
//!
//! ## Limits
//!
//! - Does not report reload failure to the caller.

/// A native command for reloading the window.
///
/// Evaluates `location.reload()` in the window; a failed eval is logged and
/// `{ "success": true }` is returned either way.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	_Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Reload Window...");

		// Drive the real webview reload so extensions, settings, and locale
		// changes take effect without restarting the process. Swallow the
		// error - VS Code's contract returns `{ success: true }` on
		// best-effort reload and extensions don't inspect it further.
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

		Ok(json!({ "success": true }))
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::{Value, json};

use tauri::{AppHandle, WebviewWindow, Wry};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
