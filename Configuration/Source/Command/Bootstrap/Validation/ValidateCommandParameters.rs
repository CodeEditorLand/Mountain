//! # LibraryMountain::Command::Bootstrap::Validation::ValidateCommandParameters: native argument validation
//!
//! ## Contract
//!
//! - `Fn(CommandName, Argument) -> Result<(), String>`: validates the argument
//!   shape of a native command before its handler runs.
//! - `CommandProvider::ExecuteCommand` calls it for every `Native` handler and
//!   refuses invalid arguments with `CommandExecution` naming the command.
//! - Refuses an invalid argument shape with a message naming the command and
//!   the expected shape (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Unknown/proxied commands have no local parameter contract and are
//!   accepted.

/// Validates the argument shape of a native command before its handler runs.
///
/// `CommandProvider::ExecuteCommand` calls this for every `Native` handler and
/// refuses invalid arguments with `CommandExecution` naming the command.
///
/// # Errors
///
/// Returns a message naming the command and the expected argument shape when
/// the argument does not satisfy the command's contract.
pub(crate) fn Fn(
	CommandName:&str,

	Argument:&Value,
) -> Result<(), String> {
	match CommandName {
		crate::Command::Registry::ID::vscode_open
		| crate::Command::Registry::ID::vscode_openFolder => {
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

		crate::Command::Registry::ID::setContext => match Argument {
			Value::String(Key) if !Key.is_empty() => Ok(()),

			_ => {
				Err("setContext requires a non-empty string context key".to_string())
			},
		},

		crate::Command::Registry::ID::workbench_action_files_save => match Argument {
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

		// Parameterless native commands: any argument is ignored.
		"mountain.helloWorld"
		| "mountain.openFile"
		| crate::Command::Registry::ID::workbench_action_files_openFile
		| crate::Command::Registry::ID::editor_action_formatDocument
		| crate::Command::Registry::ID::workbench_action_reloadWindow => Ok(()),

		// Unknown/proxied commands have no local parameter contract; the
		// registry lookup decides whether a handler exists.
		_ => Ok(()),
	}
}

use serde_json::Value;
