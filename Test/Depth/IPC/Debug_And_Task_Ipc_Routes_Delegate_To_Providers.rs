//! # LibraryMountain::Test::Depth::IPC::Debug_And_Task_Ipc_Routes_Delegate_To_Providers: Debug_And_Task_Ipc_Routes_Delegate_To_Providers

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
		&[
			"Debug::route::Fn(",
			"Task::RouteCommand::Fn(",
			"command.starts_with(\"debug:\") || command.starts_with(\"debug.\")",
			"command.starts_with(\"tasks:\") || command.starts_with(\"tasks.\")",
		],
	);

	let Debug = Read_Tree("Configuration/Source/IPC/WindServiceHandlers/SourceControl/Debug");

	Contains_All(
		&Debug,
		"Debug.rs",
		&[
			"\"debug:activeDebugSession\"",
			"\"debug:activeDebugConsole\"",
			"\"debug:activeStackItem\"",
			"\"debug:asDebugSourceUri\"",
			"\"debug.registerDebugConfigurationProvider\"",
			"\"debug.registerDebugAdapterDescriptorFactory\"",
			"\"debug.registerDebugAdapterTrackerFactory\"",
			".AddBreakpoints(Breakpoints)",
			".RemoveBreakpoints(Breakpoints)",
		],
	);

	let Task = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Task",
	);

	Contains_All(
		&Task,
		"Task.rs",
		&[
			"pub mod HandlesCommand;",
			"pub mod RouteCommand;",
			"\"tasks:taskExecutions\"",
			"RegisterTaskProvider(TaskType, Handle, Sidecar)",
		],
	);
}
