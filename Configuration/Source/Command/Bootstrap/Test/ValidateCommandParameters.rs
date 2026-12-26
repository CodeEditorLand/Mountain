//! # LibraryMountain::Command::Bootstrap::Test::ValidateCommandParameters: validation test
//!
//! ## Contract
//!
//! - `Validate_Command_Parameters_Enforces_Argument_Shapes`: asserts the
//!   accepted and refused argument shapes of
//!   `Validation::ValidateCommandParameters::Fn`.
//!
//! ## Limits
//!
//! - Test-only leaf.

#[test]
fn Validate_Command_Parameters_Enforces_Argument_Shapes() {

	assert_eq!(
		ValidateCommandParameters::Fn(
			ID::vscode_open,

			&json!("file:///tmp/a.rs")
		),

		Ok(())
	);

	assert_eq!(
		ValidateCommandParameters::Fn(
			ID::vscode_open,

			&json!({ "external": "file:///tmp/a.rs" })
		),

		Ok(())
	);

	assert!(
		ValidateCommandParameters::Fn(ID::vscode_open, &json!("")).is_err()
	);

	assert!(
		ValidateCommandParameters::Fn(ID::vscode_open, &json!(null)).is_err()
	);

	assert!(
		ValidateCommandParameters::Fn(ID::vscode_open, &json!({})).is_err()
	);

	assert_eq!(
		ValidateCommandParameters::Fn(ID::setContext, &json!("inDebugMode")),

		Ok(())
	);

	assert!(ValidateCommandParameters::Fn(ID::setContext, &json!("")).is_err());

	assert!(ValidateCommandParameters::Fn(ID::setContext, &json!(42)).is_err());

	assert_eq!(
		ValidateCommandParameters::Fn(
			ID::workbench_action_files_save,

			&json!(null)
		),

		Ok(())
	);

	assert_eq!(
		ValidateCommandParameters::Fn(
			ID::workbench_action_files_save,

			&json!({ "external": "file:///tmp/a.rs" })
		),

		Ok(())
	);

	assert!(
		ValidateCommandParameters::Fn(
			ID::workbench_action_files_save,

			&json!(7)
		)
		.is_err()
	);

	assert_eq!(
		ValidateCommandParameters::Fn(
			ID::editor_action_formatDocument,

			&json!(null)
		),

		Ok(())
	);

	assert_eq!(
		ValidateCommandParameters::Fn("mountain.helloWorld", &json!({})),

		Ok(())
	);

	assert_eq!(
		ValidateCommandParameters::Fn(
			ID::_workbench_pickWorkspaceFolder,

			&json!([[{ "placeHolder": "Choose" }]])
		),

		Ok(())
	);

	use crate::Command::Registry::ID;
}

use serde_json::json;

use crate::Command::Bootstrap::Validation::ValidateCommandParameters;
