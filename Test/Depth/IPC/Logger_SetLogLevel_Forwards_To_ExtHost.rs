//! # LibraryMountain::Test::Depth::IPC::Logger_SetLogLevel_Forwards_To_ExtHost: Logger_SetLogLevel_Forwards_To_ExtHost

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Contains_All::Fn as Contains_All;
use crate::Support::Read::Fn as Read;
use crate::Support::Root::Fn as Root;

#[test]
fn Fn() {
	let DispatchMatch =
		Read_Tree("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["\"logger:setLogLevel\"", "ExtHostLoggerService$setLogLevel"],
	);
}
