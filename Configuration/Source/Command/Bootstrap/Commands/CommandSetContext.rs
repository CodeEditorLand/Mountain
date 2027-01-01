//! # LibraryMountain::Command::Bootstrap::Commands::CommandSetContext: relay setContext to the workbench
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, Window, RunTime, Argument) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>>`: emits
//!   `sky://command/execute` with `{ id: "_setContext", args }` so the
//!   workbench's own `IContextKeyService` updates, then returns null.
//! - Refuses a failed renderer emit with an error naming `setContext`.
//!
//! ## Limits
//!
//! - Wind/Sky owns the actual context-key service; Mountain only relays the
//!   key/value pair. Delivery is fire-and-forget because VS Code's command
//!   returns void.

/// Native bridge for VS Code's built-in `setContext` command.
///
/// Extensions call `vscode.commands.executeCommand('setContext', key, value)`
/// to set UI context-key state used for when-clauses. The actual
/// `IContextKeyService` lives in the Sky workbench, so this native handler
/// relays the call to the workbench's registered `_setContext` command.
pub(in crate::Command::Bootstrap) fn Fn(
	_ApplicationHandle:AppHandle<Wry>,

	Window:WebviewWindow<Wry>,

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

		Window
			.emit("sky://command/execute", Relay_Payload(&Argument))
			.map_err(|Error| format!("setContext relay failed: {}", Error))?;

		Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Command:Bootstrap",
			),
		)
	})
}

/// Build the `sky://command/execute` payload for the workbench `_setContext`
/// command, preserving both positional and single-value argument shapes.
fn Relay_Payload(Argument:&Value) -> Value {

	json!({ "args": (match Argument {
		Value::Null => json!([]),

		Value::Array(_) => Argument.clone(),

		_ => json!([Argument.clone()]),
	}), "id": "_setContext" })
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::{Value, json};

use tauri::{AppHandle, Emitter, WebviewWindow, Wry};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn relay_payload_keeps_positional_and_scalar_arguments() {
		assert_eq!(
			Relay_Payload(&json!(["inDebugMode", true])),

			json!({ "args": ["inDebugMode", true], "id": "_setContext" })
		);

		assert_eq!(
			Relay_Payload(&json!("inDebugMode")),

			json!({ "args": ["inDebugMode"], "id": "_setContext" })
		);

		assert_eq!(
			Relay_Payload(&Value::Null),

			json!({ "args": [], "id": "_setContext" })
		);
	}
}
