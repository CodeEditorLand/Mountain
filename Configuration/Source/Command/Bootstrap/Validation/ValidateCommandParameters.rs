//! # LibraryMountain::Command::Bootstrap::Validation::ValidateCommandParameters: native argument validation
//!
//! ## Contract
//!
//! - `Fn(CommandName, Argument) -> Result<(), String>`: validates the argument
//!   shape of a native command before its handler runs, dispatching on the
//!   generated command gateway's `Arguments` contract key
//!   (`Contribution_Gateway_Arguments`). `VSCodeOpen`, `SetContext` and
//!   `SaveDocument` carry a contract; every other key (parameterless native,
//!   relay and unknown/proxied commands) accepts any argument.
//! - `CommandProvider::ExecuteCommand` calls it for every `Native` handler and
//!   refuses invalid arguments with `CommandExecution` naming the command.
//! - Refuses an invalid argument shape with a message naming the command and
//!   the expected shape (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The contract key is derived from the route handler key by the Rest
//!   contribution projection; this file owns only the validation behaviour for
//!   each contract, never a command-id lookup table.

/// Validates the argument shape of a native command before its handler runs.
///
/// `CommandProvider::ExecuteCommand` calls this for every `Native` handler and
/// refuses invalid arguments with `CommandExecution` naming the command.
///
/// # Errors
///
/// Returns a message naming the command and the expected argument shape when
/// the argument does not satisfy the command's contract.
pub(crate) fn Fn(CommandName: &str, Argument: &Value) -> Result<(), String> {
	// Argument contracts are keyed by the generated command gateway's
	// `Arguments` contract key (the route handler key), not by a local
	// command-id table: routed native commands get their contract from the
	// Rest contribution projection, and unknown / proxied / relay commands have
	// no local contract and are accepted.
	match crate::Command::Registry::Contribution_Gateway_Arguments(CommandName) {
		"VSCodeOpen" => {
			match Argument {
				Value::String(Text) if !Text.is_empty() => Ok(()),

				Value::Object(Object) => {

					if [
						"external",

						"path",

						"scheme",

						"authority",

						"query",

						"fragment",
					]
					.iter()
					.any(|Key| {
						Object
							.get(*Key)
							.is_some_and(|Each| Each.is_string() || Each.is_null())
					}) {
						Ok(())
					} else {
						Err(format!(
							"{} requires a URI (non-empty string or URI \
							 components object with external/path/scheme)",
							CommandName
						))
					}
				},

				_ => {
					Err(format!(
						"{} requires a URI (non-empty string or URI components \
						 object)",
						CommandName
					))
				},
			}
		},

		"SetContext" => match Argument {
			Value::String(Key) if !Key.is_empty() => Ok(()),

			_ => {
				Err("setContext requires a non-empty string context key".to_string())
			},
		},

		"SaveDocument" => match Argument {
			Value::Null => Ok(()),

			Value::String(Text) if !Text.is_empty() => Ok(()),

			Value::Array(Items) => match Items.first() {
				None | Some(Value::String(_)) => Ok(()),

				_ => Err(
					"workbench.action.files.save requires a URI string argument"
						.to_string(),
				),
			},

			Value::Object(Object) => {

				if ["external", "uri", "path"]
					.iter()
					.any(|Key| Object.get(*Key).is_some_and(Value::is_string)) {
					Ok(())
				} else {
					Err(
						"workbench.action.files.save requires \
						 { external | uri | path }"
							.to_string(),
					)
				}
			},

			_ => {
				Err(
					"workbench.action.files.save requires a URI string, [uri] \
					 or { external | uri }"
						.to_string(),
				)
			},
		},

		// Parameterless native commands, relay commands and unknown/proxied
		// commands have no local parameter contract; the registry lookup
		// decides whether a handler exists.
		_ => Ok(()),
	}
}

use serde_json::Value;
