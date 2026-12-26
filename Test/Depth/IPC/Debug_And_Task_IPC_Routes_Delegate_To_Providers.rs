//! # LibraryMountain::Test::Depth::IPC::Debug_And_Task_IPC_Routes_Delegate_To_Providers: Debug_And_Task_IPC_Routes_Delegate_To_Providers

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
		),

		"DispatchMatch.rs",

		&[
			"Debug::route::Fn(",

			"Task::RouteCommand::Fn(",

			"command.starts_with(\"debug:\") || command.starts_with(\"debug.\")",

			"command.starts_with(\"tasks:\") || command.starts_with(\"tasks.\")",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/SourceControl/Debug",
		),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/Task",
		),

		"Task.rs",

		&[
			"pub mod HandlesCommand;",

			"pub mod RouteCommand;",

			"\"tasks:taskExecutions\"",

			"RegisterTaskProvider(TaskType, Handle, Sidecar)",
		],
	);
}

use std::path::PathBuf;

use serde_json::json;

use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
