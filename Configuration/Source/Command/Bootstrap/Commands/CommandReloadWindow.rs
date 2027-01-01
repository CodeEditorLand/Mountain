//! # LibraryMountain::Command::Bootstrap::Commands::CommandReloadWindow: reload-window command
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: runs the typed
//!   `RunTime::Lifecycle::Window_Reload` flow (quiesce, flush persistence,
//!   evaluate `location.reload()`, restore barrier) and returns `{ "success":
//!   true }` either way.
//! - Refuses nothing: a failed eval is logged and swallowed by the lifecycle
//!   owner (mechanism: best-effort `match`).
//!
//! ## Limits
//!
//! - Does not report reload failure to the caller.

/// A native command for reloading the window.
///
/// Runs the ordered window-reload lifecycle; `{ "success": true }` is returned
/// either way.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle: AppHandle<Wry>,

	Window: WebviewWindow<Wry>,

	_RunTime: Arc<ApplicationRunTime>,

	_Argument: Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {
	Box::pin(async move {
		dev_log!("commands", "[Native Command] Executing Reload Window...");

		Ok(crate::RunTime::Lifecycle::Window_Reload::Fn(&Window))
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::Value;
use tauri::{AppHandle, WebviewWindow, Wry};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
