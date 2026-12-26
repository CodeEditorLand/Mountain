//! # LibraryMountain::IPC::ReactorDomainCommands::Test::DescriptorsMatchChannels: descriptor table agrees with Common channels

#[test]
fn Fn() {
	use std::str::FromStr;

	use Common::IPC::Channel::Enum as Channel;
	use Reactor::Routing::Contract;

	use super::super::Descriptor::{
		All,
		ArgKind,
		ArgSource,
		CancelPolicy,
		Context,
		Find,
		Lane,
		ResultKind,
	};

	let Descriptors = All::Fn();

	assert_eq!(Descriptors.len(), 161);

	// The table MUST be strictly sorted by wire so `Find::Fn` can
	// binary-search.
	for Pair in Descriptors.windows(2) {
		assert!(
			Pair[0].wire < Pair[1].wire,
			"descriptor table not sorted: {} then {}",
			Pair[0].wire,
			Pair[1].wire
		);
	}

	let Expected = [
		(
			Store::Foundation::Vocabulary::IPC::Commands_Execute,

			Channel::CommandsExecute,

			"commands:execute",

			"IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

			Lane::Enum::High,

			"commands.execute",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Commands_Execute_Command,

			Channel::CommandsExecuteCommand,

			"commands:executeCommand",

			"IPC::WindServiceHandlers::Dispatch::Commands::Execute::Fn",

			Lane::Enum::Normal,

			"commands.executeCommand",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Commands_Get_All,

			Channel::CommandsGetAll,

			"commands:getAll",

			"IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

			Lane::Enum::Normal,

			"commands.getAll",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Commands_Get_Commands,

			Channel::CommandsGetCommands,

			"commands:getCommands",

			"IPC::WindServiceHandlers::Dispatch::Commands::GetAll::Fn",

			Lane::Enum::Normal,

			"commands.getCommands",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_Get,

			Channel::ConfigurationGet,

			"configuration:get",

			"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

			Lane::Enum::Normal,

			"configuration.get",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_Get_Value,

			Channel::ConfigurationGetValue,

			"configuration:getValue",

			"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

			Lane::Enum::Normal,

			"configuration.getValue",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_Inspect,

			Channel::ConfigurationInspect,

			"configuration:inspect",

			"IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

			Lane::Enum::Normal,

			"configuration.inspect",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_Lookup,

			Channel::ConfigurationLookup,

			"configuration:lookup",

			"IPC::WindServiceHandlers::Editor::Configuration::Get::Fn",

			Lane::Enum::Normal,

			"configuration.lookup",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change,

			Channel::ConfigurationOnDidChange,

			"configuration:onDidChange",

			"IPC::WindServiceHandlers::Editor::Configuration::Router::route::Fn",

			Lane::Enum::Normal,

			"configuration.onDidChange",

			Contract::Event(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_Update,

			Channel::ConfigurationUpdate,

			"configuration:update",

			"IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

			Lane::Enum::Normal,

			"configuration.update",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Configuration_Update_Value,

			Channel::ConfigurationUpdateValue,

			"configuration:updateValue",

			"IPC::WindServiceHandlers::Editor::Configuration::Update::Fn",

			Lane::Enum::Normal,

			"configuration.updateValue",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Debug_Add_Breakpoints,

			Channel::DebugAddBreakpoints,

			"debug:addBreakpoints",

			"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

			Lane::Enum::Normal,

			"debug.addBreakpoints",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Debug_As_Debug_Source_URI,

			Channel::DebugAsDebugSourceURI,

			"debug:asDebugSourceUri",

			"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

			Lane::Enum::Normal,

			"debug.asDebugSourceUri",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Debug_Get_Breakpoints,

			Channel::DebugGetBreakpoints,

			"debug:getBreakpoints",

			"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

			Lane::Enum::Normal,

			"debug.getBreakpoints",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Debug_Remove_Breakpoints,

			Channel::DebugRemoveBreakpoints,

			"debug:removeBreakpoints",

			"IPC::WindServiceHandlers::SourceControl::Debug::route::Fn",

			Lane::Enum::Normal,

			"debug.removeBreakpoints",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Decorations_Clear,

			Channel::DecorationsClear,

			"decorations:clear",

			"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsClear::Fn",

			Lane::Enum::Normal,

			"decorations.clear",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Decorations_Get_Many,

			Channel::DecorationsGetMany,

			"decorations:getMany",

			"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsGetMany::Fn",

			Lane::Enum::Normal,

			"decorations.getMany",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Decorations_Set,

			Channel::DecorationsSet,

			"decorations:set",

			"IPC::WindServiceHandlers::Editor::UI::Decorations::DecorationsSet::Fn",

			Lane::Enum::Normal,

			"decorations.set",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Environment_Get,

			Channel::EnvironmentGet,

			"environment:get",

			"IPC::WindServiceHandlers::Editor::Configuration::EnvironmentGet::Fn",

			Lane::Enum::Normal,

			"environment.get",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Cancel,

			Channel::GitCancel,

			"git:cancel",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Normal,

			"git.cancel",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Checkout,

			Channel::GitCheckout,

			"git:checkout",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Normal,

			"git.checkout",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Clone,

			Channel::GitClone,

			"git:clone",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Low,

			"git.clone",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Exec,

			Channel::GitExec,

			"git:exec",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Normal,

			"git.exec",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Fetch,

			Channel::GitFetch,

			"git:fetch",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Low,

			"git.fetch",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Is_Available,

			Channel::GitIsAvailable,

			"git:isAvailable",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Normal,

			"git.isAvailable",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Pull,

			Channel::GitPull,

			"git:pull",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Low,

			"git.pull",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Push,

			Channel::GitPush,

			"git:push",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Normal,

			"git.push",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Rev_List_Count,

			Channel::GitRevListCount,

			"git:revListCount",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Low,

			"git.revListCount",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Git_Rev_Parse,

			Channel::GitRevParse,

			"git:revParse",

			"IPC::WindServiceHandlers::SourceControl::Git::Router::route",

			Lane::Enum::Normal,

			"git.revParse",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Keybinding_Add,

			Channel::KeybindingAdd,

			"keybinding:add",

			"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingAdd::Fn",

			Lane::Enum::Normal,

			"keybinding.add",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Keybinding_Evaluate_When,

			Channel::KeybindingEvaluateWhen,

			"keybinding:evaluateWhen",

			"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingEvaluateWhen::Fn",

			Lane::Enum::Normal,

			"keybinding.evaluateWhen",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Keybinding_Get_All,

			Channel::KeybindingGetAll,

			"keybinding:getAll",

			"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingGetAll::Fn",

			Lane::Enum::Normal,

			"keybinding.getAll",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Keybinding_Lookup,

			Channel::KeybindingLookup,

			"keybinding:lookup",

			"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingLookup::Fn",

			Lane::Enum::High,

			"keybinding.lookup",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Keybinding_Remove,

			Channel::KeybindingRemove,

			"keybinding:remove",

			"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingRemove::Fn",

			Lane::Enum::Normal,

			"keybinding.remove",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Keybinding_Resolve,

			Channel::KeybindingResolve,

			"keybinding:resolve",

			"IPC::WindServiceHandlers::Editor::UI::Keybinding::KeybindingResolve::Fn::Fn",

			Lane::Enum::Normal,

			"keybinding.resolve",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Accept_Detach_Instance_Reply,

			Channel::LocalPTYAcceptDetachInstanceReply,

			"localPty:acceptDetachInstanceReply",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

			Lane::Enum::Normal,

			"localPty.acceptDetachInstanceReply",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Acknowledge_Data_Event,

			Channel::LocalPTYAcknowledgeDataEvent,

			"localPty:acknowledgeDataEvent",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.acknowledgeDataEvent",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Attach_To_Process,

			Channel::LocalPTYAttachToProcess,

			"localPty:attachToProcess",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::AttachToProcess::Fn",

			Lane::Enum::Normal,

			"localPty.attachToProcess",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Clear_Buffer,

			Channel::LocalPTYClearBuffer,

			"localPty:clearBuffer",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Clear_Buffer::Fn",

			Lane::Enum::Normal,

			"localPty.clearBuffer",

			Contract::Request(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Create_Process,

			Channel::LocalPTYCreateProcess,

			"localPty:createProcess",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess::Fn",

			Lane::Enum::Normal,

			"localPty.createProcess",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Detach_From_Process,

			Channel::LocalPTYDetachFromProcess,

			"localPty:detachFromProcess",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::DetachFromProcess::Fn",

			Lane::Enum::Normal,

			"localPty.detachFromProcess",

			Contract::Notification(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Dispose,

			Channel::LocalPTYDispose,

			"localPty:dispose",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

			Lane::Enum::Normal,

			"localPty.dispose",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Free_Port_Kill_Process,

			Channel::LocalPTYFreePortKillProcess,

			"localPty:freePortKillProcess",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.freePortKillProcess",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Backend_OS,

			Channel::LocalPTYGetBackendOS,

			"localPty:getBackendOS",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.getBackendOS",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Cwd,

			Channel::LocalPTYGetCwd,

			"localPty:getCwd",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Cwd::Fn",

			Lane::Enum::Normal,

			"localPty.getCwd",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Default_System_Shell,

			Channel::LocalPTYGetDefaultSystemShell,

			"localPty:getDefaultSystemShell",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetDefaultShell::Fn",

			Lane::Enum::Normal,

			"localPty.getDefaultSystemShell",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Environment,

			Channel::LocalPTYGetEnvironment,

			"localPty:getEnvironment",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetEnvironment::Fn",

			Lane::Enum::Normal,

			"localPty.getEnvironment",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Initial_Cwd,

			Channel::LocalPTYGetInitialCwd,

			"localPty:getInitialCwd",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Get_Initial_Cwd::Fn",

			Lane::Enum::Normal,

			"localPty.getInitialCwd",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Latency,

			Channel::LocalPTYGetLatency,

			"localPty:getLatency",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.getLatency",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Performance_Marks,

			Channel::LocalPTYGetPerformanceMarks,

			"localPty:getPerformanceMarks",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.getPerformanceMarks",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Profiles,

			Channel::LocalPTYGetProfiles,

			"localPty:getProfiles",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYGetProfiles::Fn",

			Lane::Enum::Normal,

			"localPty.getProfiles",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Revived_PTY_New_ID,

			Channel::LocalPTYGetRevivedPTYNewID,

			"localPty:getRevivedPtyNewId",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.getRevivedPtyNewId",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Terminal_Layout_Info,

			Channel::LocalPTYGetTerminalLayoutInfo,

			"localPty:getTerminalLayoutInfo",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.getTerminalLayoutInfo",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Get_WSL_Path,

			Channel::LocalPTYGetWSLPath,

			"localPty:getWslPath",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

			Lane::Enum::Normal,

			"localPty.getWslPath",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Input,

			Channel::LocalPTYInput,

			"localPty:input",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

			Lane::Enum::Normal,

			"localPty.input",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Install_Auto_Reply,

			Channel::LocalPTYInstallAutoReply,

			"localPty:installAutoReply",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.installAutoReply",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_List_Processes,

			Channel::LocalPTYListProcesses,

			"localPty:listProcesses",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.listProcesses",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Orphan_Question_Reply,

			Channel::LocalPTYOrphanQuestionReply,

			"localPty:orphanQuestionReply",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.orphanQuestionReply",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Process_Binary,

			Channel::LocalPTYProcessBinary,

			"localPty:processBinary",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

			Lane::Enum::Normal,

			"localPty.processBinary",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Reduce_Connection_Grace_Time,

			Channel::LocalPTYReduceConnectionGraceTime,

			"localPty:reduceConnectionGraceTime",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.reduceConnectionGraceTime",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Refresh_Property,

			Channel::LocalPTYRefreshProperty,

			"localPty:refreshProperty",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.refreshProperty",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Request_Detach_Instance,

			Channel::LocalPTYRequestDetachInstance,

			"localPty:requestDetachInstance",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

			Lane::Enum::Normal,

			"localPty.requestDetachInstance",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Resize,

			Channel::LocalPTYResize,

			"localPty:resize",

			"IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYResize::Fn",

			Lane::Enum::Normal,

			"localPty.resize",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Revive_Terminal_Processes,

			Channel::LocalPTYReviveTerminalProcesses,

			"localPty:reviveTerminalProcesses",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.reviveTerminalProcesses",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Send_Signal,

			Channel::LocalPTYSendSignal,

			"localPty:sendSignal",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Send_Signal::Fn",

			Lane::Enum::Normal,

			"localPty.sendSignal",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Serialize_Terminal_State,

			Channel::LocalPTYSerializeTerminalState,

			"localPty:serializeTerminalState",

			"IPC::WindServiceHandlers::Native::Terminal::Session::SerializeTerminalState::Fn",

			Lane::Enum::Normal,

			"localPty.serializeTerminalState",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Active,

			Channel::LocalPTYSetActive,

			"localPty:setActive",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.setActive",

			Contract::Notification(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Cwd,

			Channel::LocalPTYSetCwd,

			"localPty:setCwd",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.setCwd",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Interacted,

			Channel::LocalPTYSetInteracted,

			"localPty:setInteracted",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.setInteracted",

			Contract::Notification(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Next_Command_ID,

			Channel::LocalPTYSetNextCommandID,

			"localPty:setNextCommandId",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

			Lane::Enum::Normal,

			"localPty.setNextCommandId",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Parent_Window,

			Channel::LocalPTYSetParentWindow,

			"localPty:setParentWindow",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

			Lane::Enum::Normal,

			"localPty.setParentWindow",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Shell_Integration_Active,

			Channel::LocalPTYSetShellIntegrationActive,

			"localPty:setShellIntegrationActive",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.setShellIntegrationActive",

			Contract::Notification(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Terminal_Layout_Info,

			Channel::LocalPTYSetTerminalLayoutInfo,

			"localPty:setTerminalLayoutInfo",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.setTerminalLayoutInfo",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Unicode_Version,

			Channel::LocalPTYSetUnicodeVersion,

			"localPty:setUnicodeVersion",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Acknowledge::Fn",

			Lane::Enum::Normal,

			"localPty.setUnicodeVersion",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_End,

			Channel::LocalPTYShellExecutionEnd,

			"localPty:shellExecutionEnd",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.shellExecutionEnd",

			Contract::Notification(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Shell_Execution_Start,

			Channel::LocalPTYShellExecutionStart,

			"localPty:shellExecutionStart",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.shellExecutionStart",

			Contract::Notification(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown,

			Channel::LocalPTYShutdown,

			"localPty:shutdown",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

			Lane::Enum::Normal,

			"localPty.shutdown",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown_All,

			Channel::LocalPTYShutdownAll,

			"localPty:shutdownAll",

			"IPC::WindServiceHandlers::Native::Terminal::Session::PTYMisc::Shutdown_All::Fn",

			Lane::Enum::Normal,

			"localPty.shutdownAll",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Spawn,

			Channel::LocalPTYSpawn,

			"localPty:spawn",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

			Lane::Enum::Normal,

			"localPty.spawn",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Start,

			Channel::LocalPTYStart,

			"localPty:start",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.start",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Uninstall_All_Auto_Replies,

			Channel::LocalPTYUninstallAllAutoReplies,

			"localPty:uninstallAllAutoReplies",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.uninstallAllAutoReplies",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Icon,

			Channel::LocalPTYUpdateIcon,

			"localPty:updateIcon",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.updateIcon",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Property,

			Channel::LocalPTYUpdateProperty,

			"localPty:updateProperty",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.updateProperty",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Title,

			Channel::LocalPTYUpdateTitle,

			"localPty:updateTitle",

			"IPC::WindServiceHandlers::Native::Terminal::TerminalRouter::route",

			Lane::Enum::Normal,

			"localPty.updateTitle",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Local_PTY_Write,

			Channel::LocalPTYWrite,

			"localPty:write",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

			Lane::Enum::Normal,

			"localPty.write",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Notification_End_Progress,

			Channel::NotificationEndProgress,

			"notification:endProgress",

			"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationEndProgress::Fn",

			Lane::Enum::High,

			"notification.endProgress",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Notification_Show,

			Channel::NotificationShow,

			"notification:show",

			"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShow::Fn",

			Lane::Enum::High,

			"notification.show",

			Contract::Request(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Notification_Show_Progress,

			Channel::NotificationShowProgress,

			"notification:showProgress",

			"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationShowProgress::Fn",

			Lane::Enum::High,

			"notification.showProgress",

			Contract::Request(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Notification_Update_Progress,

			Channel::NotificationUpdateProgress,

			"notification:updateProgress",

			"IPC::WindServiceHandlers::Editor::UI::Notification::NotificationUpdateProgress::Fn",

			Lane::Enum::High,

			"notification.updateProgress",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Output_Append_Line,

			Channel::OutputAppendLine,

			"output:appendLine",

			"IPC::WindServiceHandlers::Editor::Output::OutputAppendLine::Fn",

			Lane::Enum::Normal,

			"output.appendLine",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Output_Clear,

			Channel::OutputClear,

			"output:clear",

			"IPC::WindServiceHandlers::Editor::Output::OutputClear::Fn",

			Lane::Enum::Normal,

			"output.clear",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Output_Create,

			Channel::OutputCreate,

			"output:create",

			"IPC::WindServiceHandlers::Editor::Output::OutputCreate::Fn",

			Lane::Enum::Normal,

			"output.create",

			Contract::Request(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Output_Dispose,

			Channel::OutputDispose,

			"output:dispose",

			"IPC::WindServiceHandlers::Editor::Output::OutputDispose::Fn",

			Lane::Enum::Normal,

			"output.dispose",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Output_Replace,

			Channel::OutputReplace,

			"output:replace",

			"IPC::WindServiceHandlers::Editor::Output::OutputReplace::Fn",

			Lane::Enum::Normal,

			"output.replace",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Output_Show,

			Channel::OutputShow,

			"output:show",

			"IPC::WindServiceHandlers::Editor::Output::OutputShow::Fn",

			Lane::Enum::Normal,

			"output.show",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Process_Get_Arch,

			Channel::ProcessGetArch,

			"process:getArch",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"process.getArch",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Process_Get_CPU_Info,

			Channel::ProcessGetCPUInfo,

			"process:getCpuInfo",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"process.getCpuInfo",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Process_Get_Exec_Path,

			Channel::ProcessGetExecPath,

			"process:getExecPath",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"process.getExecPath",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Process_Get_Memory_Info,

			Channel::ProcessGetMemoryInfo,

			"process:getMemoryInfo",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"process.getMemoryInfo",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Process_Get_Pid,

			Channel::ProcessGetPid,

			"process:getPid",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"process.getPid",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Process_Get_Platform,

			Channel::ProcessGetPlatform,

			"process:getPlatform",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"process.getPlatform",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Progress_Begin,

			Channel::ProgressBegin,

			"progress:begin",

			"IPC::WindServiceHandlers::Editor::UI::Progress::ProgressBegin::Fn",

			Lane::Enum::Normal,

			"progress.begin",

			Contract::Request(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Progress_End,

			Channel::ProgressEnd,

			"progress:end",

			"IPC::WindServiceHandlers::Editor::UI::Progress::ProgressEnd::Fn",

			Lane::Enum::Normal,

			"progress.end",

			Contract::Notification(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Scm_Get_Source_Controls,

			Channel::SCMGetSourceControls,

			"scm:getSourceControls",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"scm.getSourceControls",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Scm_Set_Active_Provider,

			Channel::SCMSetActiveProvider,

			"scm:setActiveProvider",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"scm.setActiveProvider",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Cancel,

			Channel::SearchCancel,

			"search:cancel",

			"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

			Lane::Enum::Normal,

			"search.cancel",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Clear_Cache,

			Channel::SearchClearCache,

			"search:clearCache",

			"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

			Lane::Enum::Normal,

			"search.clearCache",

			Contract::Request(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_File_Search,

			Channel::SearchFileSearch,

			"search:fileSearch",

			"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

			Lane::Enum::Normal,

			"search.fileSearch",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Find_Files,

			Channel::SearchFindFiles,

			"search:findFiles",

			"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

			Lane::Enum::Low,

			"search.findFiles",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Find_In_Files,

			Channel::SearchFindInFiles,

			"search:findInFiles",

			"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

			Lane::Enum::Low,

			"search.findInFiles",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_On_Did_Change_Result,

			Channel::SearchOnDidChangeResult,

			"search:onDidChangeResult",

			"IPC::WindServiceHandlers::Editor::Search::SearchRouter::route",

			Lane::Enum::Normal,

			"search.onDidChangeResult",

			Contract::Event(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Search_File,

			Channel::SearchSearchFile,

			"search:searchFile",

			"IPC::WindServiceHandlers::Editor::Search::FindFiles::Fn",

			Lane::Enum::Normal,

			"search.searchFile",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Search_Text,

			Channel::SearchSearchText,

			"search:searchText",

			"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

			Lane::Enum::Normal,

			"search.searchText",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Search_Text_Search,

			Channel::SearchTextSearch,

			"search:textSearch",

			"IPC::WindServiceHandlers::Editor::Search::FindInFiles::Fn::Fn",

			Lane::Enum::Normal,

			"search.textSearch",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Close,

			Channel::StorageClose,

			"storage:close",

			"IPC::WindServiceHandlers::Editor::Storage::Router::route",

			Lane::Enum::Normal,

			"storage.close",

			Contract::Request(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Delete,

			Channel::StorageDelete,

			"storage:delete",

			"IPC::WindServiceHandlers::Editor::Storage::StorageDelete::Fn",

			Lane::Enum::Normal,

			"storage.delete",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Get,

			Channel::StorageGet,

			"storage:get",

			"IPC::WindServiceHandlers::Editor::Storage::StorageGet::Fn",

			Lane::Enum::Normal,

			"storage.get",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Get_Items,

			Channel::StorageGetItems,

			"storage:getItems",

			"IPC::WindServiceHandlers::Editor::Storage::StorageGetItems::Fn",

			Lane::Enum::Normal,

			"storage.getItems",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Is_Used,

			Channel::StorageIsUsed,

			"storage:isUsed",

			"IPC::WindServiceHandlers::Editor::Storage::StorageIsUsed::Fn::Fn",

			Lane::Enum::Normal,

			"storage.isUsed",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Keys,

			Channel::StorageKeys,

			"storage:keys",

			"IPC::WindServiceHandlers::Editor::Storage::StorageKeys::Fn",

			Lane::Enum::Normal,

			"storage.keys",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Log_Storage,

			Channel::StorageLogStorage,

			"storage:logStorage",

			"IPC::WindServiceHandlers::Editor::Storage::Router::route",

			Lane::Enum::Low,

			"storage.logStorage",

			Contract::Notification(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items,

			Channel::StorageOnDidChangeItems,

			"storage:onDidChangeItems",

			"IPC::WindServiceHandlers::Editor::Storage::Router::route",

			Lane::Enum::Low,

			"storage.onDidChangeItems",

			Contract::Event(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Optimize,

			Channel::StorageOptimize,

			"storage:optimize",

			"IPC::WindServiceHandlers::Editor::Storage::Router::route",

			Lane::Enum::Low,

			"storage.optimize",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Set,

			Channel::StorageSet,

			"storage:set",

			"IPC::WindServiceHandlers::Editor::Storage::StorageSet::Fn",

			Lane::Enum::Normal,

			"storage.set",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Storage_Update_Items,

			Channel::StorageUpdateItems,

			"storage:updateItems",

			"IPC::WindServiceHandlers::Editor::Storage::StorageUpdateItems::Fn",

			Lane::Enum::Normal,

			"storage.updateItems",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Tasks_Execute_Task,

			Channel::TasksExecuteTask,

			"tasks:executeTask",

			"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

			Lane::Enum::Normal,

			"tasks.executeTask",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Tasks_Get_Task_Execution,

			Channel::TasksGetTaskExecution,

			"tasks:getTaskExecution",

			"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

			Lane::Enum::Normal,

			"tasks.getTaskExecution",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Tasks_Get_Tasks,

			Channel::TasksGetTasks,

			"tasks:getTasks",

			"Track::Effect::CreateEffectForRequest::Task::RouteCommand::Fn",

			Lane::Enum::Normal,

			"tasks.getTasks",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Terminal_Create,

			Channel::TerminalCreate,

			"terminal:create",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn",

			Lane::Enum::High,

			"terminal.create",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Terminal_Dispose,

			Channel::TerminalDispose,

			"terminal:dispose",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalDispose::Fn",

			Lane::Enum::High,

			"terminal.dispose",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Terminal_Hide,

			Channel::TerminalHide,

			"terminal:hide",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalHide::Fn",

			Lane::Enum::High,

			"terminal.hide",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Terminal_Send_Text,

			Channel::TerminalSendText,

			"terminal:sendText",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalSendText::Fn",

			Lane::Enum::High,

			"terminal.sendText",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Terminal_Show,

			Channel::TerminalShow,

			"terminal:show",

			"IPC::WindServiceHandlers::Native::Terminal::Session::TerminalShow::Fn",

			Lane::Enum::High,

			"terminal.show",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Themes_Get_Active,

			Channel::ThemesGetActive,

			"themes:getActive",

			"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesGetActive::Fn",

			Lane::Enum::Normal,

			"themes.getActive",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Themes_List,

			Channel::ThemesList,

			"themes:list",

			"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesList::Fn",

			Lane::Enum::Normal,

			"themes.list",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Themes_Set,

			Channel::ThemesSet,

			"themes:set",

			"IPC::WindServiceHandlers::Editor::UI::Themes::ThemesSet::Fn",

			Lane::Enum::Normal,

			"themes.set",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Window_Get_Active_Window_Count,

			Channel::WindowGetActiveWindowCount,

			"window:getActiveWindowCount",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"window.getActiveWindowCount",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Window_Set_Title,

			Channel::WindowSetTitle,

			"window:setTitle",

			"IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Fn",

			Lane::Enum::Normal,

			"window.setTitle",

			Contract::Request(),

			Context::Enum::ApplicationHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workbench_Get_Configuration,

			Channel::WorkbenchGetConfiguration,

			"workbench:getConfiguration",

			"IPC::WindServiceHandlers::Editor::Configuration::Workbench::Fn",

			Lane::Enum::Normal,

			"workbench.getConfiguration",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty,

			Channel::WorkingCopyGetAllDirty,

			"workingCopy:getAllDirty",

			"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetAllDirty::Fn",

			Lane::Enum::Normal,

			"workingCopy.getAllDirty",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count,

			Channel::WorkingCopyGetDirtyCount,

			"workingCopy:getDirtyCount",

			"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyGetDirtyCount::Fn",

			Lane::Enum::Normal,

			"workingCopy.getDirtyCount",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty,

			Channel::WorkingCopyIsDirty,

			"workingCopy:isDirty",

			"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopyIsDirty::Fn",

			Lane::Enum::Normal,

			"workingCopy.isDirty",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty,

			Channel::WorkingCopySetDirty,

			"workingCopy:setDirty",

			"IPC::WindServiceHandlers::Editor::UI::WorkingCopy::WorkingCopySetDirty::Fn",

			Lane::Enum::Normal,

			"workingCopy.setDirty",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder,

			Channel::WorkSpacesAddFolder,

			"workspaces:addFolder",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

			Lane::Enum::High,

			"workspaces.addFolder",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Add_Recently_Opened,

			Channel::WorkSpacesAddRecentlyOpened,

			"workspaces:addRecentlyOpened",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::Normal,

			"workspaces.addRecentlyOpened",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders,

			Channel::WorkSpacesAddWorkSpaceFolders,

			"workspaces:addWorkSpaceFolders",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder::Fn",

			Lane::Enum::Normal,

			"workspaces.addWorkSpaceFolders",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Clear_Recently_Opened,

			Channel::WorkSpacesClearRecentlyOpened,

			"workspaces:clearRecentlyOpened",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::Normal,

			"workspaces.clearRecentlyOpened",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Create_Untitled_Workspace,

			Channel::WorkSpacesCreateUntitledWorkSpace,

			"workspaces:createUntitledWorkspace",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::High,

			"workspaces.createUntitledWorkspace",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Delete_Untitled_Workspace,

			Channel::WorkSpacesDeleteUntitledWorkSpace,

			"workspaces:deleteUntitledWorkspace",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::High,

			"workspaces.deleteUntitledWorkspace",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Enter_Workspace,

			Channel::WorkSpacesEnterWorkSpace,

			"workspaces:enterWorkspace",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::High,

			"workspaces.enterWorkspace",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces,

			Channel::WorkSpacesGetDirtyWorkSpaces,

			"workspaces:getDirtyWorkspaces",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::Normal,

			"workspaces.getDirtyWorkspaces",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Folders,

			Channel::WorkSpacesGetFolders,

			"workspaces:getFolders",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

			Lane::Enum::Normal,

			"workspaces.getFolders",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Name,

			Channel::WorkSpacesGetName,

			"workspaces:getName",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetName::Fn",

			Lane::Enum::Normal,

			"workspaces.getName",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Recently_Opened,

			Channel::WorkSpacesGetRecentlyOpened,

			"workspaces:getRecentlyOpened",

			"IPC::WindServiceHandlers::Shared::Utilities::Path::RecentlyOpened::Read::Fn",

			Lane::Enum::Normal,

			"workspaces.getRecentlyOpened",

			Contract::ReadOnlyRequest(),

			Context::Enum::Detached,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Work_Space_Name,

			Channel::WorkspacesGetWorkSpaceName,

			"workspaces:getWorkSpaceName",

			"IPC::WindServiceHandlers::Workspace::Navigation::Label::LabelGetWorkSpace::Fn",

			Lane::Enum::Normal,

			"workspaces.getWorkSpaceName",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace,

			Channel::WorkSpacesGetWorkSpace,

			"workspaces:getWorkspace",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

			Lane::Enum::Normal,

			"workspaces.getWorkspace",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Folders,

			Channel::WorkSpacesGetWorkSpaceFolders,

			"workspaces:getWorkspaceFolders",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders::Fn",

			Lane::Enum::Normal,

			"workspaces.getWorkspaceFolders",

			Contract::ReadOnlyRequest(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier,

			Channel::WorkSpacesGetWorkSpaceIdentifier,

			"workspaces:getWorkspaceIdentifier",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::Normal,

			"workspaces.getWorkspaceIdentifier",

			Contract::ReadOnlyRequest(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder,

			Channel::WorkSpacesRemoveFolder,

			"workspaces:removeFolder",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

			Lane::Enum::High,

			"workspaces.removeFolder",

			Contract::Request(),

			Context::Enum::Runtime,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Recently_Opened,

			Channel::WorkSpacesRemoveRecentlyOpened,

			"workspaces:removeRecentlyOpened",

			"IPC::WindServiceHandlers::Editor::Workspaces::WorkSpacesRouter::route",

			Lane::Enum::Normal,

			"workspaces.removeRecentlyOpened",

			Contract::Request(),

			Context::Enum::RuntimeAndHandle,
		),

		(
			Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders,

			Channel::WorkSpacesRemoveWorkSpaceFolders,

			"workspaces:removeWorkSpaceFolders",

			"IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder::Fn",

			Lane::Enum::Normal,

			"workspaces.removeWorkSpaceFolders",

			Contract::Request(),

			Context::Enum::Runtime,
		),
	];

	assert_eq!(Descriptors.len(), Expected.len());

	for (
		Descriptor,
		(
			Wire,
			ChannelVariant,
			WireText,
			Target,
			ExpectedLane,
			CapabilityId,
			ExpectedContract,
			ExpectedContext,
		),
	) in Descriptors.iter().zip(Expected.iter())
	{
		assert_eq!(Descriptor.wire, *Wire);

		assert_eq!(Descriptor.wire, *WireText);

		assert_eq!(Descriptor.channel, *ChannelVariant);

		assert_eq!(
			Channel::from_str(Descriptor.wire).unwrap(),
			Descriptor.channel
		);

		assert_eq!(Descriptor.channel.AsStr(), Descriptor.wire);

		assert_eq!(
			Descriptor.lane,
			Lane::Enum::from(Descriptor.channel.Priority())
		);

		assert_eq!(Descriptor.lane, *ExpectedLane);

		assert_eq!(Descriptor.result, ResultKind::Enum::Json);

		assert_eq!(Descriptor.cancel, CancelPolicy::Enum::None);

		assert_eq!(Descriptor.feature_gate, Some("ReactorDomainCommands"));

		assert_eq!(Descriptor.target, *Target);

		assert_eq!(
			Descriptor.capability,
			Reactor::Capability::Capability::new(*CapabilityId)
		);

		assert_eq!(Descriptor.fallback, Reactor::Capability::Fallback::Legacy);

		assert_eq!(Descriptor.contract, *ExpectedContract);

		assert_eq!(Descriptor.context, *ExpectedContext);

		assert!(!Descriptor.result_layout.is_empty());

		let Found =
			Find::Fn(Descriptor.wire).expect("descriptor found by wire");

		assert!(std::ptr::eq(Found, Descriptor));
	}

	let ByWire = |Wire:&str| Find::Fn(Wire).expect("descriptor");

	let Environment =
		ByWire(Store::Foundation::Vocabulary::IPC::Environment_Get);

	assert_eq!(Environment.args.len(), 1);

	assert_eq!(Environment.args[0].name, "environment key");

	assert_eq!(Environment.args[0].source, ArgSource::Enum::Positional(0));

	assert_eq!(Environment.args[0].kind, ArgKind::Enum::String);

	assert!(Environment.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Storage_Log_Storage,
		Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "payload");

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(!Descriptor.args[0].required);
	}

	// Runtime-dependent argument shapes.
	for Wire in [
		Store::Foundation::Vocabulary::IPC::Configuration_Get,
		Store::Foundation::Vocabulary::IPC::Configuration_Get_Value,
		Store::Foundation::Vocabulary::IPC::Configuration_Lookup,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "configuration key");

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(!Descriptor.args[0].required);
	}

	let Inspect =
		ByWire(Store::Foundation::Vocabulary::IPC::Configuration_Inspect);

	assert_eq!(Inspect.args.len(), 2);

	assert_eq!(Inspect.args[0].name, "configuration key");

	assert_eq!(Inspect.args[1].name, "overrides");

	assert_eq!(Inspect.args[1].source, ArgSource::Enum::Positional(1));

	assert!(!Inspect.args[0].required);

	assert!(!Inspect.args[1].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Configuration_Update,
		Store::Foundation::Vocabulary::IPC::Configuration_Update_Value,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "configuration key");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "configuration value");

		assert_eq!(Descriptor.args[1].source, ArgSource::Enum::Positional(1));

		assert_eq!(Descriptor.args[1].kind, ArgKind::Enum::Json);

		assert!(Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Storage_Get,
		Store::Foundation::Vocabulary::IPC::Storage_Delete,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "storage key");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(Descriptor.args[0].required);
	}

	let Set = ByWire(Store::Foundation::Vocabulary::IPC::Storage_Set);

	assert_eq!(Set.args.len(), 2);

	assert_eq!(Set.args[0].name, "storage key");

	assert_eq!(Set.args[0].kind, ArgKind::Enum::String);

	assert!(Set.args[0].required);

	assert_eq!(Set.args[1].name, "storage value");

	assert_eq!(Set.args[1].kind, ArgKind::Enum::Json);

	assert!(Set.args[1].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Storage_Get_Items,
		Store::Foundation::Vocabulary::IPC::Storage_Is_Used,
		Store::Foundation::Vocabulary::IPC::Storage_Update_Items,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "request");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(!Descriptor.args[0].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder,
		Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "folder uri");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "folder name");

		assert_eq!(Descriptor.args[1].kind, ArgKind::Enum::Json);

		assert!(!Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder,

		Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "folder uri");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(Descriptor.args[0].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Search_File_Search,
		Store::Foundation::Vocabulary::IPC::Search_Find_Files,
		Store::Foundation::Vocabulary::IPC::Search_Search_File,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "include pattern");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(Descriptor.args[0].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Search_Find_In_Files,
		Store::Foundation::Vocabulary::IPC::Search_Search_Text,
		Store::Foundation::Vocabulary::IPC::Search_Text_Search,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "query or pattern");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(Descriptor.args[0].required);
	}

	let Cancel = ByWire(Store::Foundation::Vocabulary::IPC::Search_Cancel);

	assert_eq!(Cancel.args.len(), 1);

	assert_eq!(Cancel.args[0].name, "search id");

	assert_eq!(Cancel.args[0].kind, ArgKind::Enum::Json);

	assert!(!Cancel.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Configuration_On_Did_Change,

		Store::Foundation::Vocabulary::IPC::Search_Clear_Cache,

		Store::Foundation::Vocabulary::IPC::Search_On_Did_Change_Result,

		Store::Foundation::Vocabulary::IPC::Storage_Close,

		Store::Foundation::Vocabulary::IPC::Storage_Keys,

		Store::Foundation::Vocabulary::IPC::Storage_Optimize,

		Store::Foundation::Vocabulary::IPC::Workbench_Get_Configuration,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Folders,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Folders,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Name,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Work_Space_Name,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Workspace_Identifier,

		Store::Foundation::Vocabulary::IPC::Workspaces_Get_Dirty_Workspaces,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Acknowledge_Data_Event,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Accept_Detach_Instance_Reply,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Backend_OS,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Default_System_Shell,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Environment,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Latency,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Performance_Marks,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Profiles,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Terminal_Layout_Info,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_WSL_Path,

		Store::Foundation::Vocabulary::IPC::Local_PTY_List_Processes,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Orphan_Question_Reply,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Reduce_Connection_Grace_Time,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Request_Detach_Instance,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Serialize_Terminal_State,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Next_Command_ID,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Parent_Window,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Unicode_Version,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown_All,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Icon,

		Store::Foundation::Vocabulary::IPC::Local_PTY_Update_Title,

		Store::Foundation::Vocabulary::IPC::Process_Get_Arch,

		Store::Foundation::Vocabulary::IPC::Process_Get_CPU_Info,

		Store::Foundation::Vocabulary::IPC::Process_Get_Exec_Path,

		Store::Foundation::Vocabulary::IPC::Process_Get_Memory_Info,

		Store::Foundation::Vocabulary::IPC::Process_Get_Pid,

		Store::Foundation::Vocabulary::IPC::Process_Get_Platform,

		Store::Foundation::Vocabulary::IPC::Window_Get_Active_Window_Count,
	] {
		assert!(ByWire(Wire).args.is_empty(), "{Wire} declares no arguments");
	}

	// Process, window and localPty argument shapes.
	for Wire in [
		Store::Foundation::Vocabulary::IPC::Terminal_Create,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Spawn,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "options");

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(!Descriptor.args[0].required);
	}

	let CreateProcess =
		ByWire(Store::Foundation::Vocabulary::IPC::Local_PTY_Create_Process);

	assert_eq!(CreateProcess.args.len(), 1);

	assert_eq!(
		CreateProcess.args[0].name,
		"create options or positional arguments"
	);

	assert_eq!(CreateProcess.args[0].kind, ArgKind::Enum::Json);

	assert!(!CreateProcess.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Terminal_Send_Text,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Input,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Process_Binary,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Write,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "terminal_id");

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Number);

		assert!(!Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "text");

		assert_eq!(Descriptor.args[1].source, ArgSource::Enum::Positional(1));

		assert_eq!(Descriptor.args[1].kind, ArgKind::Enum::String);

		assert!(!Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Terminal_Dispose,
		Store::Foundation::Vocabulary::IPC::Terminal_Hide,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Dispose,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Shutdown,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "terminal_id");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Number);

		assert!(!Descriptor.args[0].required);
	}

	let Show = ByWire(Store::Foundation::Vocabulary::IPC::Terminal_Show);

	assert_eq!(Show.args.len(), 2);

	assert_eq!(Show.args[0].name, "terminal_id");

	assert_eq!(Show.args[0].kind, ArgKind::Enum::Number);

	assert!(!Show.args[0].required);

	assert_eq!(Show.args[1].name, "preserve_focus");

	assert_eq!(Show.args[1].source, ArgSource::Enum::Positional(1));

	assert_eq!(Show.args[1].kind, ArgKind::Enum::Bool);

	assert!(!Show.args[1].required);

	let Resize = ByWire(Store::Foundation::Vocabulary::IPC::Local_PTY_Resize);

	assert_eq!(Resize.args.len(), 3);

	assert_eq!(Resize.args[0].name, "terminal id or options");

	assert_eq!(Resize.args[1].name, "columns");

	assert_eq!(Resize.args[2].name, "rows");

	for Arg in Resize.args {
		assert_eq!(Arg.kind, ArgKind::Enum::Json);

		assert!(!Arg.required);
	}

	let Layout = ByWire(
		Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Terminal_Layout_Info,
	);

	assert_eq!(Layout.args.len(), 1);

	assert_eq!(Layout.args[0].name, "layout payload");

	assert_eq!(Layout.args[0].kind, ArgKind::Enum::Json);

	assert!(!Layout.args[0].required);

	// Literal localPty atoms and debug:asDebugSourceUri argument shapes.
	for Wire in [
		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Cwd,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Initial_Cwd,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Clear_Buffer,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "terminal_id");

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::Json);

		assert!(!Descriptor.args[0].required);
	}

	let SendSignal =
		ByWire(Store::Foundation::Vocabulary::IPC::Local_PTY_Send_Signal);

	assert_eq!(SendSignal.args.len(), 2);

	assert_eq!(SendSignal.args[0].name, "terminal_id");

	assert_eq!(SendSignal.args[0].kind, ArgKind::Enum::Json);

	assert!(!SendSignal.args[0].required);

	assert_eq!(SendSignal.args[1].name, "signal");

	assert_eq!(SendSignal.args[1].source, ArgSource::Enum::Positional(1));

	assert_eq!(SendSignal.args[1].kind, ArgKind::Enum::Json);

	assert!(!SendSignal.args[1].required);

	let SourceUri =
		ByWire(Store::Foundation::Vocabulary::IPC::Debug_As_Debug_Source_URI);

	assert_eq!(SourceUri.args.len(), 2);

	assert_eq!(SourceUri.args[0].name, "source");

	assert_eq!(SourceUri.args[0].kind, ArgKind::Enum::Json);

	assert!(!SourceUri.args[0].required);

	assert_eq!(SourceUri.args[1].name, "session");

	assert_eq!(SourceUri.args[1].source, ArgSource::Enum::Positional(1));

	assert_eq!(SourceUri.args[1].kind, ArgKind::Enum::Json);

	assert!(!SourceUri.args[1].required);

	// Application-handle-only output, notification, progress and window rows.
	for Wire in [
		Store::Foundation::Vocabulary::IPC::Output_Clear,
		Store::Foundation::Vocabulary::IPC::Output_Dispose,
		Store::Foundation::Vocabulary::IPC::Output_Show,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "channel");

		assert_eq!(Descriptor.args[0].source, ArgSource::Enum::Positional(0));

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(!Descriptor.args[0].required);
	}

	let OutputCreate =
		ByWire(Store::Foundation::Vocabulary::IPC::Output_Create);

	assert_eq!(OutputCreate.args.len(), 1);

	assert_eq!(OutputCreate.args[0].name, "channel");

	assert_eq!(OutputCreate.args[0].kind, ArgKind::Enum::String);

	assert!(!OutputCreate.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Output_Append_Line,
		Store::Foundation::Vocabulary::IPC::Output_Replace,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "channel");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(!Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "text");

		assert_eq!(Descriptor.args[1].source, ArgSource::Enum::Positional(1));

		assert_eq!(Descriptor.args[1].kind, ArgKind::Enum::String);

		assert!(!Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Notification_End_Progress,
		Store::Foundation::Vocabulary::IPC::Progress_End,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "id");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		assert!(!Descriptor.args[0].required);
	}

	let NotificationShow =
		ByWire(Store::Foundation::Vocabulary::IPC::Notification_Show);

	assert_eq!(NotificationShow.args.len(), 3);

	assert_eq!(NotificationShow.args[0].name, "message");

	assert_eq!(NotificationShow.args[0].kind, ArgKind::Enum::String);

	assert_eq!(NotificationShow.args[1].name, "severity");

	assert_eq!(NotificationShow.args[1].source, ArgSource::Enum::Positional(1));

	assert_eq!(NotificationShow.args[1].kind, ArgKind::Enum::String);

	assert_eq!(NotificationShow.args[2].name, "actions");

	assert_eq!(NotificationShow.args[2].source, ArgSource::Enum::Positional(2));

	assert_eq!(NotificationShow.args[2].kind, ArgKind::Enum::Json);

	for Arg in NotificationShow.args {
		assert!(!Arg.required);
	}

	let NotificationShowProgress =
		ByWire(Store::Foundation::Vocabulary::IPC::Notification_Show_Progress);

	assert_eq!(NotificationShowProgress.args.len(), 2);

	assert_eq!(NotificationShowProgress.args[0].name, "title");

	assert_eq!(NotificationShowProgress.args[0].kind, ArgKind::Enum::String);

	assert_eq!(NotificationShowProgress.args[1].name, "cancellable");

	assert_eq!(
		NotificationShowProgress.args[1].source,
		ArgSource::Enum::Positional(1)
	);

	assert_eq!(NotificationShowProgress.args[1].kind, ArgKind::Enum::Bool);

	assert!(!NotificationShowProgress.args[0].required);

	assert!(!NotificationShowProgress.args[1].required);

	let NotificationUpdateProgress = ByWire(
		Store::Foundation::Vocabulary::IPC::Notification_Update_Progress,
	);

	assert_eq!(NotificationUpdateProgress.args.len(), 3);

	assert_eq!(NotificationUpdateProgress.args[0].name, "id");

	assert_eq!(NotificationUpdateProgress.args[0].kind, ArgKind::Enum::String);

	assert_eq!(NotificationUpdateProgress.args[1].name, "increment");

	assert_eq!(
		NotificationUpdateProgress.args[1].source,
		ArgSource::Enum::Positional(1)
	);

	assert_eq!(NotificationUpdateProgress.args[1].kind, ArgKind::Enum::Number);

	assert_eq!(NotificationUpdateProgress.args[2].name, "message");

	assert_eq!(
		NotificationUpdateProgress.args[2].source,
		ArgSource::Enum::Positional(2)
	);

	assert_eq!(NotificationUpdateProgress.args[2].kind, ArgKind::Enum::String);

	for Arg in NotificationUpdateProgress.args {
		assert!(!Arg.required);
	}

	let ProgressBegin =
		ByWire(Store::Foundation::Vocabulary::IPC::Progress_Begin);

	assert_eq!(ProgressBegin.args.len(), 3);

	assert_eq!(ProgressBegin.args[0].name, "location");

	assert_eq!(ProgressBegin.args[0].kind, ArgKind::Enum::String);

	assert_eq!(ProgressBegin.args[1].name, "title");

	assert_eq!(ProgressBegin.args[1].source, ArgSource::Enum::Positional(1));

	assert_eq!(ProgressBegin.args[1].kind, ArgKind::Enum::String);

	assert_eq!(ProgressBegin.args[2].name, "cancellable");

	assert_eq!(ProgressBegin.args[2].source, ArgSource::Enum::Positional(2));

	assert_eq!(ProgressBegin.args[2].kind, ArgKind::Enum::Bool);

	for Arg in ProgressBegin.args {
		assert!(!Arg.required);
	}

	let WindowSetTitle =
		ByWire(Store::Foundation::Vocabulary::IPC::Window_Set_Title);

	assert_eq!(WindowSetTitle.args.len(), 1);

	assert_eq!(WindowSetTitle.args[0].name, "title");

	assert_eq!(WindowSetTitle.args[0].kind, ArgKind::Enum::String);

	assert!(!WindowSetTitle.args[0].required);

	// Runtime-dependent native command, debug, SCM, theme and working-copy
	// argument shapes.
	let DebugBreakpoints =
		ByWire(Store::Foundation::Vocabulary::IPC::Debug_Add_Breakpoints);

	assert_eq!(DebugBreakpoints.args.len(), 1);

	assert_eq!(DebugBreakpoints.args[0].name, "breakpoints");

	assert_eq!(DebugBreakpoints.args[0].kind, ArgKind::Enum::Json);

	assert!(!DebugBreakpoints.args[0].required);

	let DebugRemoveBreakpoints =
		ByWire(Store::Foundation::Vocabulary::IPC::Debug_Remove_Breakpoints);

	assert_eq!(DebugRemoveBreakpoints.args.len(), 1);

	assert_eq!(DebugRemoveBreakpoints.args[0].name, "breakpoints");

	assert_eq!(DebugRemoveBreakpoints.args[0].kind, ArgKind::Enum::Json);

	assert!(!DebugRemoveBreakpoints.args[0].required);

	let ScmSetActiveProvider =
		ByWire(Store::Foundation::Vocabulary::IPC::Scm_Set_Active_Provider);

	assert_eq!(ScmSetActiveProvider.args.len(), 1);

	assert_eq!(ScmSetActiveProvider.args[0].name, "handle");

	assert_eq!(ScmSetActiveProvider.args[0].kind, ArgKind::Enum::Number);

	assert!(!ScmSetActiveProvider.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty,
		Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args[0].name, "uri");

		assert_eq!(Descriptor.args[0].kind, ArgKind::Enum::String);

		// Optional so a missing URI reproduces the handler's own
		// `workingCopy:<wire> requires uri` error.
		assert!(!Descriptor.args[0].required);
	}

	let WorkingCopySetDirty =
		ByWire(Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty);

	assert_eq!(WorkingCopySetDirty.args.len(), 2);

	assert_eq!(WorkingCopySetDirty.args[1].name, "dirty");

	assert_eq!(
		WorkingCopySetDirty.args[1].source,
		ArgSource::Enum::Positional(1)
	);

	// JSON so absent, null and non-booleans default to `true` like
	// `ArgBoolTrue`.
	assert_eq!(WorkingCopySetDirty.args[1].kind, ArgKind::Enum::Json);

	assert!(!WorkingCopySetDirty.args[1].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Commands_Get_All,
		Store::Foundation::Vocabulary::IPC::Commands_Get_Commands,
		Store::Foundation::Vocabulary::IPC::Debug_Get_Breakpoints,
		Store::Foundation::Vocabulary::IPC::Scm_Get_Source_Controls,
		Store::Foundation::Vocabulary::IPC::Themes_Get_Active,
		Store::Foundation::Vocabulary::IPC::Themes_List,
		Store::Foundation::Vocabulary::IPC::Working_Copy_Get_All_Dirty,
		Store::Foundation::Vocabulary::IPC::Working_Copy_Get_Dirty_Count,
	] {
		assert!(ByWire(Wire).args.is_empty(), "{Wire} declares no arguments");
	}

	// Wires still served by the default dispatcher are not registered here.
	for Unsupported in [
		"storage:getFallbackApplicationStorageItems",
		"terminal:layoutInfo",
		"decorations:get",
		"output:append",
		"progress:report",
		"themes:getColorTheme",
		"commands:registerCommand",
		"commands:unregisterCommand",
		"commands:onDidRegisterCommand",
		"commands:onDidExecuteCommand",
		"auth:getSessions",
		"scm:createSourceControl",
		"debug:startDebugging",
		"debug:getSessions",
		"git:status",
		"file:readFile",
		"file:writeFile",
		"bogus:wire",
	] {
		assert!(
			Find::Fn(Unsupported).is_none(),
			"{Unsupported} must stay on the default dispatcher"
		);
	}
}
