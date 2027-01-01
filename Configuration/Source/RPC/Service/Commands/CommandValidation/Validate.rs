//! # LibraryMountain::RPC::Service::Commands::CommandValidation::Validate: command argument validation

use super::CommandsCommandValidation;

impl CommandsCommandValidation {

	/// Validates the argument shape of a native command before execution.
	///
	/// Delegates to the canonical execution-time validator
	/// (`Command::Bootstrap::Validation::ValidateCommandParameters::Fn`) so the
	/// RPC handle and the command executor agree on every parameter contract.
	///
	/// # Errors
	///
	/// Returns the validator's message naming the command and expected shape.
	pub fn Validate(
		&self,

		CommandName:&str,

		Argument:&Value,
	) -> Result<(), String> {
		crate::Command::Bootstrap::Validation::ValidateCommandParameters::Fn(
			CommandName,

			Argument,
		)
	}
}

#[cfg(test)]
mod Test {
	/// The handle delegates to the canonical validator for native commands.
	#[test]
	fn Validates_Native_Command_Arguments() {
		let Handle = super::super::CommandsCommandValidation::new();

		assert!(
			Handle
				.Validate(
					crate::Command::Registry::ID::vscode_open,

					&json!("/tmp/readme.md"),
				)
				.is_ok()
		);

		assert!(
			Handle
				.Validate(crate::Command::Registry::ID::vscode_open, &json!({}),)
				.is_err()
		);

		assert!(
			Handle
				.Validate(crate::Command::Registry::ID::setContext, &json!(""),)
				.is_err()
		);

		assert!(Handle.Validate("mountain.helloWorld", &json!({})).is_ok());
	}

	use serde_json::json;
}

use serde_json::Value;
