//! # LibraryMountain::Command::Bootstrap::Test::PickWorkspaceFolderOptions: option unwrapping test
//!
//! ## Contract
//!
//! - `Pick_Workspace_Folder_Options_Unwraps_Nested_Arguments`: asserts that
//!   `Commands::PickWorkspaceFolder::PickWorkspaceFolderOptions::Fn` unwraps
//!   nested arrays and returns `{}` for non-object inputs.
//!
//! ## Limits
//!
//! - Test-only leaf.

use serde_json::json;

use crate::Command::Bootstrap::Commands::PickWorkspaceFolder::PickWorkspaceFolderOptions;

#[test]
fn Pick_Workspace_Folder_Options_Unwraps_Nested_Arguments() {
	let Options = json!({ "placeHolder": "Choose a folder" });

	let Nested = json!([[Options.clone()]]);

	assert_eq!(PickWorkspaceFolderOptions::Fn(&Nested), Options);

	assert_eq!(PickWorkspaceFolderOptions::Fn(&Options), Options);

	assert_eq!(PickWorkspaceFolderOptions::Fn(&json!(null)), json!({}));

	assert_eq!(PickWorkspaceFolderOptions::Fn(&json!([[[]]])), json!({}));
}
