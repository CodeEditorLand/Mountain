//! # LibraryMountain::Test::Grove::Grove::Grove_Route_Table: Grove_Route_Table

#[test]
fn Fn() {

	for Command in [
		"grove:registerService",

		"grove:updateService",

		"grove:heartbeat",

		"grove:unregisterService",

		"grove:getServiceInfo",

		"grove:getAllServices",
	] {
		assert!(
			Route::Fn(Command, &[]).is_some(),

			"{Command} must route to a handler"
		);
	}

	assert!(Route::Fn("grove:unknownCommand", &[]).is_none());

	assert!(Route::Fn("storage:get", &[]).is_none());
}

use crate::Support::Call::Fn as Call;

use LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route;

use serde_json::{Value, json};
