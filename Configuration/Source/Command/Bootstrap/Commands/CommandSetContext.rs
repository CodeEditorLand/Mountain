//! # LibraryMountain::Command::Bootstrap::Commands::CommandSetContext: setContext no-op
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: logs the value at
//!   `commands-verbose` and returns null so `CommandProvider` does not raise
//!   "not found".
//! - Refuses nothing: the real VS Code command returns void (mechanism:
//!   infallible `Ok`).
//!
//! ## Limits
//!
//! - Wind/Sky owns the actual context-key service; Mountain only logs.

/// Native no-op for VS Code's built-in `setContext` command.
///
/// Extensions call `vscode.commands.executeCommand('setContext', key, value)`
/// to set UI context-key state used for when-clauses. Wind/Sky owns the
/// actual context-key service; Mountain logs the value at `commands-verbose`
/// and returns null so CommandProvider does not raise "not found". Returns
/// null because the real VS Code command returns void.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	_Window:WebviewWindow<Wry>,

	_RunTime:Arc<ApplicationRunTime>,

	Argument:Value,
) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> {

	Box::pin(async move {
		// setContext fires on every UI state change (focus, view toggle,
		// gitlens mode, SCM repo change). ~130 calls per session. Route
		// to `commands-verbose` so per-keypress context changes don't
		// flood the default log.
		dev_log!(
			"commands-verbose",

			"[Native Command] setContext: {}",

			Argument
		);

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::Struct::New(
				"Command:Bootstrap",
			),
		)
	})
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::Value;

use tauri::{AppHandle, WebviewWindow, Wry};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
