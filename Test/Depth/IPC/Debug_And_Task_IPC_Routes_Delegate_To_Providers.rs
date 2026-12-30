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
			"command.starts_with(\"debug:\") || command.starts_with(\"debug.\")",
			"command.starts_with(\"tasks:\") || command.starts_with(\"tasks.\")",
		],
	);

	assert!(
		!Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch"
		)
		.contains("Task::RouteCommand"),
		"tasks:* and tasks.* forward to the stock TS/Node Tasks owner; Mountain keeps no native Task router arm"
	);

	let DebugTree = Read_Tree(
		"Configuration/Source/IPC/WindServiceHandlers/SourceControl/Debug",
	);

	Contains_All(
		&DebugTree,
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
			"\"debug.startDebugging\"",
			"\"debug.stopDebugging\"",
			"Debug.Start",
			"Debug.Stop",
			"ForwardToCocoon::Fn(\"debug\", command, Arguments)",
		],
	);

	assert!(
		!DebugTree.contains("debug:startDebugging: Debug.Start effect unavailable"),
		"the legacy colon wire must relay to Cocoon instead of running the native Debug.Start effect"
	);

	assert!(
		!DebugTree.contains("debug:stopDebugging: Debug.Stop effect unavailable"),
		"the legacy colon wire must relay to Cocoon instead of running the native Debug.Stop effect"
	);

	let DebugProviderTree = Read_Tree(
		"Configuration/Source/Environment/Runtime/DebugProvider",
	);

	Contains_All(
		&DebugProviderTree,
		"DebugProvider",
		&[
			"pub(crate) fn IsStockDebugOwner() -> bool",
			"NativeExtensionHostRPC::IsActive()",
			"pub(crate) struct StockDebugOwnerGate",
			"impl Common::Surface::Runtime::OwnerGate for StockDebugOwnerGate",
			"fn Admit(&self, Owner:&str) -> Result<(), String>",
			"pub(crate) fn AdmitDebugFallback",
			"pub(crate) fn RequireDebugFallback",
			"Error_Common::Enum::NotImplemented",
			"Debug::StartDebugging",
			"Debug::StopDebugging",
			"Debug::SendCommand",
			"Debug::Evaluate",
			"Debug::GetBreakpoints",
			"Debug::AddBreakpoints",
			"Debug::RemoveBreakpoints",
			"Debug::RegisterDebugConfigurationProvider",
			"Debug::RegisterDebugAdapterDescriptorFactory",
			"Debug::RegisterDebugAdapterTrackerFactory",
			"Debug::RegisterDebugVisualizationProvider",
			"Debug::RegisterDebugVisualizationTreeProvider",
		],
	);

	let ImplDebug = Read(
		"Configuration/Source/Environment/Runtime/DebugProvider/Contract/ImplDebug.rs",
	);

	assert!(
		ImplDebug.matches("RequireDebugFallback(").count() >= 12,
		"every parallel Debug::Trait session/breakpoint/registration entry point must be behind the canonical OwnerGate"
	);

	assert!(
		ImplDebug.matches("IsStockDebugOwner()").count() >= 4,
		"the active-session/stack/console/session-list reads must yield to stock MainThreadDebugService"
	);

	let DebugEffect = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Debug",
	);

	Contains_All(
		&DebugEffect,
		"Debug CreateEffect",
		&[
			"crate::Environment::Runtime::DebugProvider::AdmitDebugFallback(MethodName)",
			"crate::MainThreadOwnership::Row(MethodName)",
			"MountainForward=false",
			"debug.dap-response",
		],
	);

	assert!(
		!DebugProviderTree.contains("StockOwnedDebugMethods")
			&& !DebugEffect.contains("StockOwnedDebugMethods"),
		"the native debug refusal set must be derived from generated MainThread ownership rows, never a hand-maintained method list"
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
