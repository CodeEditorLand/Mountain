//! # LibraryMountain::Test::Grove::Support::Call: run one grove command

/// Runs one `grove:*` command and unwraps its JSON reply.
pub fn Fn(Command: &str, Arguments: &[Value]) -> Value {
	Route::Fn(Command, Arguments)
		.unwrap_or_else(|| panic!("{Command} must route"))
		.unwrap_or_else(|Error| panic!("{Command} must answer JSON: {Error}"))
}

use LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route;

use serde_json::Value;
