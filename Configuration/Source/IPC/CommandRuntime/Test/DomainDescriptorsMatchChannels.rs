//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDescriptorsMatchChannels: descriptor table agrees with Common channels
//!
//! ## Contract
//!
//! - The test derives every expected column from canonical facts or descriptor
//!   invariants instead of mirroring the table: `wire` from `channel.AsStr()`,
//!   `lane` from `channel.Priority()`, the capability id from the wire's
//!   `domain.verb` policy, fixed policy from the table constants, and authored
//!   policy by comparing the expanded descriptor with the `Rows::ROWS` source
//!   row it came from.
//! - Strict ascending wire order, unique channels/wires/capabilities, non-empty
//!   metadata and the argument-shape invariants are asserted for every row; the
//!   routing contract and runtime context are authored policy validated against
//!   their closed vocabularies (every combination is a legal descriptor value).
//! - Argument-shape assertions below pin the decode contract (names, sources,
//!   kinds, required flags) of the authored rows.

#[test]
fn Fn() {
	use std::str::FromStr;

	use Common::IPC::Channel::Enum as Channel;
	use Reactor::Routing::Contract;

	use crate::IPC::CommandDescriptor::{
		All::Domain as All,
		ArgKind,
		ArgSource,
		CancelPolicy,
		Context,
		DomainRows as Rows,
		Expand,
		Find,
		Lane,
		ResultKind,
	};

	let Descriptors = All::Fn();

	// One expanded descriptor per authored source row.
	assert_eq!(Descriptors.len(), Rows::ROWS.len());

	assert_eq!(Descriptors.len(), Expand::DOMAIN_ROW_COUNT);

	assert_eq!(Expand::Domain_All().len(), Descriptors.len());

	// Every authored row satisfies the same const-evaluated invariants the
	// table's compile-time assertion checks.
	assert!(Expand::Valid(Rows::ROWS, false));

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

	let mut Seen_Wires = BBTreeSet::new();

	let mut Seen_Channels = BBTreeSet::new();

	let mut Seen_Capabilities = BBTreeSet::new();

	for (Descriptor, Source) in Descriptors.iter().zip(Rows::ROWS.iter()) {
		// The expansion is a pure projection of the authored row.
		assert_eq!(Descriptor.channel, Source.channel);

		assert_eq!(Descriptor.args.len(), Source.args.len());

		assert_eq!(Descriptor.result_layout, Source.result_layout);

		assert_eq!(Descriptor.target, Source.target);

		assert_eq!(Descriptor.context, Source.context);

		assert_eq!(Descriptor.contract, Source.contract);

		assert_eq!(
			Descriptor.capability,
			Reactor::Capability::Capability::new(Source.capability)
		);

		// Derived wire and lane agree with the canonical channel table.
		assert_eq!(Descriptor.wire, Descriptor.channel.AsStr());

		assert_eq!(Descriptor.wire, Source.channel.AsStr());

		assert_eq!(
			Channel::from_str(Descriptor.wire).unwrap(),
			Descriptor.channel
		);

		assert_eq!(
			Descriptor.lane,
			Lane::ReactorDescriptorLaneEnum::from(
				Descriptor.channel.Priority()
			)
		);

		assert_eq!(
			Descriptor.lane,
			Lane::ReactorDescriptorLaneEnum::From_Priority(
				Descriptor.channel.Priority()
			)
		);

		// Fixed table policy is derived, never authored per row.
		assert_eq!(
			Descriptor.result,
			ResultKind::ReactorDescriptorResultKind::JSON
		);

		assert_eq!(
			Descriptor.cancel,
			CancelPolicy::ReactorDescriptorCancelPolicy::None
		);

		assert_eq!(Descriptor.feature_gate, Some(All::FEATURE_GATE));

		assert_eq!(Descriptor.feature_gate, Some("ReactorDomainCommands"));

		assert_eq!(Descriptor.fallback, Reactor::Capability::Fallback::Legacy);

		// The capability id is the wire with `:` spelled as `.`, i.e.
		// `<namespace>.<verb>`; both the canonical policy and the direct
		// derivation must agree with the descriptor.
		assert_eq!(
			Descriptor.capability.as_str(),
			Descriptor.wire.replace(':', ".").as_str()
		);

		assert!(Expand::Capability_Valid_Domain(
			Descriptor.channel,
			Descriptor.capability.as_str()
		));

		// Authored metadata is non-empty and routing metadata stays inside its
		// closed vocabulary.
		assert!(!Descriptor.target.is_empty());

		assert!(!Descriptor.result_layout.is_empty());

		assert!(matches!(
			Descriptor.context,
			Context::CommandDescriptorContext::Detached
				| Context::CommandDescriptorContext::Runtime
				| Context::CommandDescriptorContext::ApplicationHandle
				| Context::CommandDescriptorContext::RuntimeAndHandle
		));

		assert!(
			[
				Contract::Request(),
				Contract::ReadOnlyRequest(),
				Contract::Event(),
				Contract::Notification(),
			]
			.contains(&Descriptor.contract)
		);

		// Wires, channels and capability ids are unique, and every wire
		// resolves to this exact row.
		assert!(
			Seen_Wires.insert(Descriptor.wire),
			"duplicate wire {}",
			Descriptor.wire
		);

		assert!(
			Seen_Channels.insert(Descriptor.channel.Name()),
			"duplicate channel {}",
			Descriptor.channel.Name()
		);

		assert!(
			Seen_Capabilities.insert(Descriptor.capability.as_str()),
			"duplicate capability {}",
			Descriptor.capability.as_str()
		);

		assert!(std::ptr::eq(
			Find::Fn(Descriptor.wire).expect("descriptor found by wire"),
			Descriptor
		));
	}

	let ByWire = |Wire: &str| Find::Fn(Wire).expect("descriptor");

	let Environment =
		ByWire(Store::Foundation::Vocabulary::IPC::Environment_Get);

	assert_eq!(Environment.args.len(), 1);

	assert_eq!(Environment.args[0].name, "environment key");

	assert_eq!(
		Environment.args[0].source,
		ArgSource::ArgumentSource::Positional(0)
	);

	assert_eq!(Environment.args[0].kind, ArgKind::ArgumentKind::String);

	assert!(Environment.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Storage_Log_Storage,
		Store::Foundation::Vocabulary::IPC::Storage_On_Did_Change_Items,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "payload");

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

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

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

		assert!(!Descriptor.args[0].required);
	}

	let Inspect =
		ByWire(Store::Foundation::Vocabulary::IPC::Configuration_Inspect);

	assert_eq!(Inspect.args.len(), 2);

	assert_eq!(Inspect.args[0].name, "configuration key");

	assert_eq!(Inspect.args[1].name, "overrides");

	assert_eq!(
		Inspect.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert!(!Inspect.args[0].required);

	assert!(!Inspect.args[1].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Configuration_Update,
		Store::Foundation::Vocabulary::IPC::Configuration_Update_Value,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "configuration key");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

		assert!(Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "configuration value");

		assert_eq!(
			Descriptor.args[1].source,
			ArgSource::ArgumentSource::Positional(1)
		);

		assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::JSON);

		assert!(Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Storage_Get,
		Store::Foundation::Vocabulary::IPC::Storage_Delete,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "storage key");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

		assert!(Descriptor.args[0].required);
	}

	let Set = ByWire(Store::Foundation::Vocabulary::IPC::Storage_Set);

	assert_eq!(Set.args.len(), 2);

	assert_eq!(Set.args[0].name, "storage key");

	assert_eq!(Set.args[0].kind, ArgKind::ArgumentKind::String);

	assert!(Set.args[0].required);

	assert_eq!(Set.args[1].name, "storage value");

	assert_eq!(Set.args[1].kind, ArgKind::ArgumentKind::JSON);

	assert!(Set.args[1].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Storage_Get_Items,
		Store::Foundation::Vocabulary::IPC::Storage_Is_Used,
		Store::Foundation::Vocabulary::IPC::Storage_Update_Items,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "request");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

		assert!(!Descriptor.args[0].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Workspaces_Add_Folder,
		Store::Foundation::Vocabulary::IPC::Workspaces_Add_Work_Space_Folders,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "folder uri");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

		assert!(Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "folder name");

		assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::JSON);

		assert!(!Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Folder,

		Store::Foundation::Vocabulary::IPC::Workspaces_Remove_Work_Space_Folders,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "folder uri");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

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

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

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

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

		assert!(Descriptor.args[0].required);
	}

	let Cancel = ByWire(Store::Foundation::Vocabulary::IPC::Search_Cancel);

	assert_eq!(Cancel.args.len(), 1);

	assert_eq!(Cancel.args[0].name, "search id");

	assert_eq!(Cancel.args[0].kind, ArgKind::ArgumentKind::JSON);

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

		Store::Foundation::Vocabulary::IPC::Process_Get_PID,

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

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

		assert!(!Descriptor.args[0].required);
	}

	let CreateProcess =
		ByWire(Store::Foundation::Vocabulary::IPC::Local_PTY_Create_Process);

	assert_eq!(CreateProcess.args.len(), 1);

	assert_eq!(
		CreateProcess.args[0].name,
		"create options or positional arguments"
	);

	assert_eq!(CreateProcess.args[0].kind, ArgKind::ArgumentKind::JSON);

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

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::Number);

		assert!(!Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "text");

		assert_eq!(
			Descriptor.args[1].source,
			ArgSource::ArgumentSource::Positional(1)
		);

		assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::String);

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

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::Number);

		assert!(!Descriptor.args[0].required);
	}

	let Show = ByWire(Store::Foundation::Vocabulary::IPC::Terminal_Show);

	assert_eq!(Show.args.len(), 2);

	assert_eq!(Show.args[0].name, "terminal_id");

	assert_eq!(Show.args[0].kind, ArgKind::ArgumentKind::Number);

	assert!(!Show.args[0].required);

	assert_eq!(Show.args[1].name, "preserve_focus");

	assert_eq!(Show.args[1].source, ArgSource::ArgumentSource::Positional(1));

	assert_eq!(Show.args[1].kind, ArgKind::ArgumentKind::Bool);

	assert!(!Show.args[1].required);

	let Resize = ByWire(Store::Foundation::Vocabulary::IPC::Local_PTY_Resize);

	assert_eq!(Resize.args.len(), 3);

	assert_eq!(Resize.args[0].name, "terminal id or options");

	assert_eq!(Resize.args[1].name, "columns");

	assert_eq!(Resize.args[2].name, "rows");

	for Arg in Resize.args {
		assert_eq!(Arg.kind, ArgKind::ArgumentKind::JSON);

		assert!(!Arg.required);
	}

	let Layout = ByWire(
		Store::Foundation::Vocabulary::IPC::Local_PTY_Set_Terminal_Layout_Info,
	);

	assert_eq!(Layout.args.len(), 1);

	assert_eq!(Layout.args[0].name, "layout payload");

	assert_eq!(Layout.args[0].kind, ArgKind::ArgumentKind::JSON);

	assert!(!Layout.args[0].required);

	// Literal localPty atoms and debug:asDebugSourceUri argument shapes.
	for Wire in [
		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_CWD,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Get_Initial_CWD,
		Store::Foundation::Vocabulary::IPC::Local_PTY_Clear_Buffer,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "terminal_id");

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::JSON);

		assert!(!Descriptor.args[0].required);
	}

	let SendSignal =
		ByWire(Store::Foundation::Vocabulary::IPC::Local_PTY_Send_Signal);

	assert_eq!(SendSignal.args.len(), 2);

	assert_eq!(SendSignal.args[0].name, "terminal_id");

	assert_eq!(SendSignal.args[0].kind, ArgKind::ArgumentKind::JSON);

	assert!(!SendSignal.args[0].required);

	assert_eq!(SendSignal.args[1].name, "signal");

	assert_eq!(
		SendSignal.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert_eq!(SendSignal.args[1].kind, ArgKind::ArgumentKind::JSON);

	assert!(!SendSignal.args[1].required);

	let SourceURI =
		ByWire(Store::Foundation::Vocabulary::IPC::Debug_As_Debug_Source_URI);

	assert_eq!(SourceURI.args.len(), 2);

	assert_eq!(SourceURI.args[0].name, "source");

	assert_eq!(SourceURI.args[0].kind, ArgKind::ArgumentKind::JSON);

	assert!(!SourceURI.args[0].required);

	assert_eq!(SourceURI.args[1].name, "session");

	assert_eq!(
		SourceURI.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert_eq!(SourceURI.args[1].kind, ArgKind::ArgumentKind::JSON);

	assert!(!SourceURI.args[1].required);

	// Application-handle-only output, notification, progress and window rows.
	for Wire in [
		Store::Foundation::Vocabulary::IPC::Output_Clear,
		Store::Foundation::Vocabulary::IPC::Output_Dispose,
		Store::Foundation::Vocabulary::IPC::Output_Show,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "channel");

		assert_eq!(
			Descriptor.args[0].source,
			ArgSource::ArgumentSource::Positional(0)
		);

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

		assert!(!Descriptor.args[0].required);
	}

	let OutputCreate =
		ByWire(Store::Foundation::Vocabulary::IPC::Output_Create);

	assert_eq!(OutputCreate.args.len(), 1);

	assert_eq!(OutputCreate.args[0].name, "channel");

	assert_eq!(OutputCreate.args[0].kind, ArgKind::ArgumentKind::String);

	assert!(!OutputCreate.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Output_Append_Line,
		Store::Foundation::Vocabulary::IPC::Output_Replace,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 2);

		assert_eq!(Descriptor.args[0].name, "channel");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

		assert!(!Descriptor.args[0].required);

		assert_eq!(Descriptor.args[1].name, "text");

		assert_eq!(
			Descriptor.args[1].source,
			ArgSource::ArgumentSource::Positional(1)
		);

		assert_eq!(Descriptor.args[1].kind, ArgKind::ArgumentKind::String);

		assert!(!Descriptor.args[1].required);
	}

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Notification_End_Progress,
		Store::Foundation::Vocabulary::IPC::Progress_End,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args.len(), 1);

		assert_eq!(Descriptor.args[0].name, "id");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

		assert!(!Descriptor.args[0].required);
	}

	let NotificationShow =
		ByWire(Store::Foundation::Vocabulary::IPC::Notification_Show);

	assert_eq!(NotificationShow.args.len(), 3);

	assert_eq!(NotificationShow.args[0].name, "message");

	assert_eq!(NotificationShow.args[0].kind, ArgKind::ArgumentKind::String);

	assert_eq!(NotificationShow.args[1].name, "severity");

	assert_eq!(
		NotificationShow.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert_eq!(NotificationShow.args[1].kind, ArgKind::ArgumentKind::String);

	assert_eq!(NotificationShow.args[2].name, "actions");

	assert_eq!(
		NotificationShow.args[2].source,
		ArgSource::ArgumentSource::Positional(2)
	);

	assert_eq!(NotificationShow.args[2].kind, ArgKind::ArgumentKind::JSON);

	for Arg in NotificationShow.args {
		assert!(!Arg.required);
	}

	let NotificationShowProgress =
		ByWire(Store::Foundation::Vocabulary::IPC::Notification_Show_Progress);

	assert_eq!(NotificationShowProgress.args.len(), 2);

	assert_eq!(NotificationShowProgress.args[0].name, "title");

	assert_eq!(
		NotificationShowProgress.args[0].kind,
		ArgKind::ArgumentKind::String
	);

	assert_eq!(NotificationShowProgress.args[1].name, "cancellable");

	assert_eq!(
		NotificationShowProgress.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert_eq!(
		NotificationShowProgress.args[1].kind,
		ArgKind::ArgumentKind::Bool
	);

	assert!(!NotificationShowProgress.args[0].required);

	assert!(!NotificationShowProgress.args[1].required);

	let NotificationUpdateProgress = ByWire(
		Store::Foundation::Vocabulary::IPC::Notification_Update_Progress,
	);

	assert_eq!(NotificationUpdateProgress.args.len(), 3);

	assert_eq!(NotificationUpdateProgress.args[0].name, "id");

	assert_eq!(
		NotificationUpdateProgress.args[0].kind,
		ArgKind::ArgumentKind::String
	);

	assert_eq!(NotificationUpdateProgress.args[1].name, "increment");

	assert_eq!(
		NotificationUpdateProgress.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert_eq!(
		NotificationUpdateProgress.args[1].kind,
		ArgKind::ArgumentKind::Number
	);

	assert_eq!(NotificationUpdateProgress.args[2].name, "message");

	assert_eq!(
		NotificationUpdateProgress.args[2].source,
		ArgSource::ArgumentSource::Positional(2)
	);

	assert_eq!(
		NotificationUpdateProgress.args[2].kind,
		ArgKind::ArgumentKind::String
	);

	for Arg in NotificationUpdateProgress.args {
		assert!(!Arg.required);
	}

	let ProgressBegin =
		ByWire(Store::Foundation::Vocabulary::IPC::Progress_Begin);

	assert_eq!(ProgressBegin.args.len(), 3);

	assert_eq!(ProgressBegin.args[0].name, "location");

	assert_eq!(ProgressBegin.args[0].kind, ArgKind::ArgumentKind::String);

	assert_eq!(ProgressBegin.args[1].name, "title");

	assert_eq!(
		ProgressBegin.args[1].source,
		ArgSource::ArgumentSource::Positional(1)
	);

	assert_eq!(ProgressBegin.args[1].kind, ArgKind::ArgumentKind::String);

	assert_eq!(ProgressBegin.args[2].name, "cancellable");

	assert_eq!(
		ProgressBegin.args[2].source,
		ArgSource::ArgumentSource::Positional(2)
	);

	assert_eq!(ProgressBegin.args[2].kind, ArgKind::ArgumentKind::Bool);

	for Arg in ProgressBegin.args {
		assert!(!Arg.required);
	}

	let WindowSetTitle =
		ByWire(Store::Foundation::Vocabulary::IPC::Window_Set_Title);

	assert_eq!(WindowSetTitle.args.len(), 1);

	assert_eq!(WindowSetTitle.args[0].name, "title");

	assert_eq!(WindowSetTitle.args[0].kind, ArgKind::ArgumentKind::String);

	assert!(!WindowSetTitle.args[0].required);

	// Runtime-dependent native command, debug, SCM, theme and working-copy
	// argument shapes.
	let DebugBreakpoints =
		ByWire(Store::Foundation::Vocabulary::IPC::Debug_Add_Breakpoints);

	assert_eq!(DebugBreakpoints.args.len(), 1);

	assert_eq!(DebugBreakpoints.args[0].name, "breakpoints");

	assert_eq!(DebugBreakpoints.args[0].kind, ArgKind::ArgumentKind::JSON);

	assert!(!DebugBreakpoints.args[0].required);

	let DebugRemoveBreakpoints =
		ByWire(Store::Foundation::Vocabulary::IPC::Debug_Remove_Breakpoints);

	assert_eq!(DebugRemoveBreakpoints.args.len(), 1);

	assert_eq!(DebugRemoveBreakpoints.args[0].name, "breakpoints");

	assert_eq!(
		DebugRemoveBreakpoints.args[0].kind,
		ArgKind::ArgumentKind::JSON
	);

	assert!(!DebugRemoveBreakpoints.args[0].required);

	let SCMSetActiveProvider =
		ByWire(Store::Foundation::Vocabulary::IPC::SCM_Set_Active_Provider);

	assert_eq!(SCMSetActiveProvider.args.len(), 1);

	assert_eq!(SCMSetActiveProvider.args[0].name, "handle");

	assert_eq!(
		SCMSetActiveProvider.args[0].kind,
		ArgKind::ArgumentKind::Number
	);

	assert!(!SCMSetActiveProvider.args[0].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Working_Copy_Is_Dirty,
		Store::Foundation::Vocabulary::IPC::Working_Copy_Set_Dirty,
	] {
		let Descriptor = ByWire(Wire);

		assert_eq!(Descriptor.args[0].name, "uri");

		assert_eq!(Descriptor.args[0].kind, ArgKind::ArgumentKind::String);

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
		ArgSource::ArgumentSource::Positional(1)
	);

	// JSON so absent, null and non-booleans default to `true` like
	// `ArgBoolTrue`.
	assert_eq!(WorkingCopySetDirty.args[1].kind, ArgKind::ArgumentKind::JSON);

	assert!(!WorkingCopySetDirty.args[1].required);

	for Wire in [
		Store::Foundation::Vocabulary::IPC::Commands_Get_All,
		Store::Foundation::Vocabulary::IPC::Commands_Get_Commands,
		Store::Foundation::Vocabulary::IPC::Debug_Get_Breakpoints,
		Store::Foundation::Vocabulary::IPC::SCM_Get_Source_Controls,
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
		"tasks:executeTask",
		"tasks:getTaskExecution",
		"tasks:getTasks",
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

use bbtree::unsync::BBTreeSet;

use crate::IPC::CommandRuntime::Slice;
