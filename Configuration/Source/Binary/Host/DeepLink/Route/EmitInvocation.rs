//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitInvocation: emit a CLI workbench command
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <CLICommandInvocationRow>) -> Result<(), String>`: parses
//!   each validated JSON argument text back to a JSON value and emits
//!   `sky://command/execute` with `{ args, id }` through `EmitCommand`.
//!
//! ## Limits
//!
//! - An argument text that no longer parses is passed as a JSON string instead
//!   of failing the whole command; the CLI validated the text before queueing.
//! - Fire-and-forget; only proves the event was emitted.

/// Emits one workbench command invocation.
pub(super) fn Fn(
	AppHandle: &AppHandle,

	Invocation: &crate::CLI::CommandInvocation::CLICommandInvocationRow,
) -> Result<(), String> {
	let Arguments: Vec<Value> = Invocation
		.Arguments
		.iter()
		.map(|Text| {
			serde_json::from_str::<Value>(Text)
				.unwrap_or_else(|_| Value::String(Text.clone()))
		})
		.collect();

	EmitCommand::Fn(AppHandle, &Invocation.ID, Value::Array(Arguments))
}

use serde_json::Value;
use tauri::AppHandle;

use super::EmitCommand;
