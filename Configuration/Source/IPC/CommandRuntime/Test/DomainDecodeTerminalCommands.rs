//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDecodeTerminalCommands: typed decode for the process, window, localPty and terminal rows

#[test]
fn Fn() {

	use serde_json::{Value, json};

	use Store::Foundation::Vocabulary::IPC as Wire;

	use super::super::{Command, Decode};

	let DecodeOk = |WireName:&str, Arguments:&[Value]| {
		Decode::Fn::Fn::<Slice::Domain>(WireName, Arguments)
			.expect("decode ok")
			.expect("decoded")
	};

	// Every new wire decodes to a command whose `wire()` and descriptor agree
	// with the input wire.
	let Cases:[(&str, Vec<Value>); 56] = [
		(Wire::Local_PTY_Accept_Detach_Instance_Reply, Vec::new()),

		(Wire::Local_PTY_Acknowledge_Data_Event, Vec::new()),

		(Wire::Local_PTY_Clear_Buffer, vec![json!(7)]),

		(
			Wire::Local_PTY_Create_Process,

			vec![json!({ "shellLaunchConfig":{ "executable":"pwsh" } })],
		),

		(Wire::Local_PTY_Dispose, vec![json!(7)]),

		(Wire::Local_PTY_Get_Backend_OS, Vec::new()),

		(Wire::Local_PTY_Get_CWD, vec![json!(7)]),

		(Wire::Local_PTY_Get_Default_System_Shell, Vec::new()),

		(Wire::Local_PTY_Get_Environment, Vec::new()),

		(Wire::Local_PTY_Get_Initial_CWD, vec![json!(7)]),

		(Wire::Local_PTY_Get_Latency, Vec::new()),

		(Wire::Local_PTY_Get_Performance_Marks, Vec::new()),

		(Wire::Local_PTY_Get_Profiles, Vec::new()),

		(Wire::Local_PTY_Get_Terminal_Layout_Info, Vec::new()),

		(Wire::Local_PTY_Get_WSL_Path, Vec::new()),

		(Wire::Local_PTY_Input, vec![json!(7), json!("ls\r")]),

		(Wire::Local_PTY_List_Processes, Vec::new()),

		(Wire::Local_PTY_Orphan_Question_Reply, Vec::new()),

		(Wire::Local_PTY_Process_Binary, vec![json!(7), json!("data")]),

		(Wire::Local_PTY_Reduce_Connection_Grace_Time, Vec::new()),

		(Wire::Local_PTY_Request_Detach_Instance, Vec::new()),

		(
			Wire::Local_PTY_Resize,

			vec![json!({ "id":7, "cols":120, "rows":40 })],
		),

		(Wire::Local_PTY_Send_Signal, vec![json!(7), json!("SIGINT")]),

		(Wire::Local_PTY_Serialize_Terminal_State, Vec::new()),

		(Wire::Local_PTY_Set_Next_Command_ID, Vec::new()),

		(Wire::Local_PTY_Set_Parent_Window, Vec::new()),

		(Wire::Local_PTY_Set_Terminal_Layout_Info, vec![json!({ "tabs":[] })]),

		(Wire::Local_PTY_Set_Unicode_Version, Vec::new()),

		(Wire::Local_PTY_Shutdown, vec![json!(7)]),

		(Wire::Local_PTY_Shutdown_All, Vec::new()),

		(Wire::Local_PTY_Spawn, vec![json!({ "shellPath":"pwsh" })]),

		(Wire::Local_PTY_Update_Icon, Vec::new()),

		(Wire::Local_PTY_Update_Title, Vec::new()),

		(Wire::Local_PTY_Write, vec![json!(7), json!("exit\r")]),

		(Wire::Local_PTY_Free_Port_Kill_Process, vec![json!(3000)]),

		(Wire::Local_PTY_Revive_Terminal_Processes, vec![json!([{ "id":7 }])]),

		(Wire::Local_PTY_Set_Active, vec![json!(7)]),

		(Wire::Local_PTY_Set_CWD, vec![json!(7), json!("/tmp/land")]),

		(Wire::Local_PTY_Set_Interacted, vec![json!({ "id":7 })]),

		(Wire::Local_PTY_Set_Shell_Integration_Active, vec![json!(7)]),

		(Wire::Local_PTY_Shell_Execution_End, vec![json!({ "id":7 })]),

		(Wire::Local_PTY_Shell_Execution_Start, vec![json!({ "id":7 })]),

		(Wire::Local_PTY_Start, vec![json!(7)]),

		(
			Wire::Local_PTY_Update_Property,

			vec![json!(7), json!(2), json!("build")],
		),

		(Wire::Process_Get_Arch, Vec::new()),

		(Wire::Process_Get_CPU_Info, Vec::new()),

		(Wire::Process_Get_Exec_Path, Vec::new()),

		(Wire::Process_Get_Memory_Info, Vec::new()),

		(Wire::Process_Get_PID, Vec::new()),

		(Wire::Process_Get_Platform, Vec::new()),

		(Wire::Terminal_Create, vec![json!({ "shellPath":"pwsh" })]),

		(Wire::Terminal_Dispose, vec![json!(7)]),

		(Wire::Terminal_Hide, vec![json!(7)]),

		(Wire::Terminal_Send_Text, vec![json!(7), json!("ls\r")]),

		(Wire::Terminal_Show, vec![json!(7), json!(true)]),

		(Wire::Window_Get_Active_Window_Count, Vec::new()),
	];

	for (WireName, Arguments) in Cases {
		let Decoded = DecodeOk(WireName, &Arguments);

		assert_eq!(Decoded.wire(), WireName);

		assert_eq!(Decoded.descriptor().wire, WireName);
	}

	// --- runtime-free no-argument rows ignore extra arguments ---
	for (WireName, Expected) in [
		(
			Wire::Local_PTY_Accept_Detach_Instance_Reply,

			Command::Domain::LocalPTYAcceptDetachInstanceReply,
		),

		(
			Wire::Local_PTY_Acknowledge_Data_Event,

			Command::Domain::LocalPTYAcknowledgeDataEvent,
		),

		(Wire::Local_PTY_Get_Backend_OS, Command::Domain::LocalPTYGetBackendOS),

		(
			Wire::Local_PTY_Get_Default_System_Shell,

			Command::Domain::LocalPTYGetDefaultSystemShell,
		),

		(
			Wire::Local_PTY_Get_Environment,

			Command::Domain::LocalPTYGetEnvironment,
		),

		(Wire::Local_PTY_Get_Latency, Command::Domain::LocalPTYGetLatency),

		(
			Wire::Local_PTY_Get_Performance_Marks,

			Command::Domain::LocalPTYGetPerformanceMarks,
		),

		(Wire::Local_PTY_Get_Profiles, Command::Domain::LocalPTYGetProfiles),

		(Wire::Local_PTY_Get_WSL_Path, Command::Domain::LocalPTYGetWslPath),

		(
			Wire::Local_PTY_Orphan_Question_Reply,

			Command::Domain::LocalPTYOrphanQuestionReply,
		),

		(
			Wire::Local_PTY_Reduce_Connection_Grace_Time,

			Command::Domain::LocalPTYReduceConnectionGraceTime,
		),

		(
			Wire::Local_PTY_Request_Detach_Instance,

			Command::Domain::LocalPTYRequestDetachInstance,
		),

		(
			Wire::Local_PTY_Set_Next_Command_ID,

			Command::Domain::LocalPTYSetNextCommandID,
		),

		(
			Wire::Local_PTY_Set_Parent_Window,

			Command::Domain::LocalPTYSetParentWindow,
		),

		(
			Wire::Local_PTY_Set_Unicode_Version,

			Command::Domain::LocalPTYSetUnicodeVersion,
		),

		(Wire::Local_PTY_Shutdown_All, Command::Domain::LocalPTYShutdownAll),

		(Wire::Local_PTY_Update_Icon, Command::Domain::LocalPTYUpdateIcon),

		(Wire::Local_PTY_Update_Title, Command::Domain::LocalPTYUpdateTitle),

		(Wire::Process_Get_Arch, Command::Domain::ProcessGetArch),

		(Wire::Process_Get_CPU_Info, Command::Domain::ProcessGetCPUInfo),

		(Wire::Process_Get_Exec_Path, Command::Domain::ProcessGetExecPath),

		(Wire::Process_Get_Memory_Info, Command::Domain::ProcessGetMemoryInfo),

		(Wire::Process_Get_PID, Command::Domain::ProcessGetPID),

		(Wire::Process_Get_Platform, Command::Domain::ProcessGetPlatform),

		(
			Wire::Window_Get_Active_Window_Count,

			Command::Domain::WindowGetActiveWindowCount,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- terminal:create / localPty:spawn: optional JSON options ---
	assert_eq!(
		DecodeOk(Wire::Terminal_Create, &[]),

		Command::Domain::TerminalCreate { options:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Spawn, &[]),

		Command::Domain::LocalPTYSpawn { options:Value::Null }
	);

	let Options = json!({ "args":["-NoLogo"], "shellPath":"pwsh" });

	assert_eq!(
		DecodeOk(Wire::Terminal_Create, &[Options.clone()]),

		Command::Domain::TerminalCreate { options:Options.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Spawn, &[Options.clone()]),

		Command::Domain::LocalPTYSpawn { options:Options.clone() }
	);

	// --- sendText family: required u64 id + optional string text ---
	let SendBuilders:[(&str, fn(u64, String) -> Command::Domain::Enum); 4] = [
		(Wire::Terminal_Send_Text, |terminal_id, text| {
			Command::Domain::TerminalSendText { terminal_id, text }
		}),

		(Wire::Local_PTY_Input, |terminal_id, text| {
			Command::Domain::LocalPTYInput { terminal_id, text }
		}),

		(Wire::Local_PTY_Process_Binary, |terminal_id, text| {
			Command::Domain::LocalPTYProcessBinary { terminal_id, text }
		}),

		(Wire::Local_PTY_Write, |terminal_id, text| {
			Command::Domain::LocalPTYWrite { terminal_id, text }
		}),
	];

	for (WireName, Build) in SendBuilders {
		assert_eq!(
			DecodeOk(WireName, &[json!(7), json!("ls\r")]),

			Build(7, "ls\r".to_string())
		);

		assert_eq!(DecodeOk(WireName, &[json!(7)]), Build(7, String::new()));

		assert_eq!(
			DecodeOk(WireName, &[json!(7), json!("ls\r"), json!("ignored")]),

			Build(7, "ls\r".to_string())
		);

		// Missing or non-u64 ids reproduce the handler's own error string.
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]),

			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(-1), json!("ls\r")]),

			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(7.5), json!("ls\r")]),

			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		// Malformed kinds are refused by the typed decoder itself.
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!("7"), json!("ls\r")]),

			Err("Argument terminal_id must be a number".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(7), json!(42)]),

			Err("Argument text must be a string".to_string())
		);
	}

	// --- dispose family: required u64 id ---
	let DisposeBuilders:[(&str, fn(u64) -> Command::Domain::Enum); 3] = [
		(Wire::Terminal_Dispose, |terminal_id| {
			Command::Domain::TerminalDispose { terminal_id }
		}),

		(Wire::Local_PTY_Dispose, |terminal_id| {
			Command::Domain::LocalPTYDispose { terminal_id }
		}),

		(Wire::Local_PTY_Shutdown, |terminal_id| {
			Command::Domain::LocalPTYShutdown { terminal_id }
		}),
	];

	for (WireName, Build) in DisposeBuilders {
		assert_eq!(DecodeOk(WireName, &[json!(7)]), Build(7));

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]),

			Err("terminal:dispose requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(-1)]),

			Err("terminal:dispose requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!("7")]),

			Err("Argument terminal_id must be a number".to_string())
		);
	}

	// --- terminal:show: optional id default 0 + optional bool default false
	// ---
	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[]),

		Command::Domain::TerminalShow { terminal_id:0, preserve_focus:false }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(7)]),

		Command::Domain::TerminalShow { terminal_id:7, preserve_focus:false }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(7), json!(true)]),

		Command::Domain::TerminalShow { terminal_id:7, preserve_focus:true }
	);

	// Optional non-bool flags and non-u64 numbers fall back to the handler
	// defaults (`false`, `0`).
	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(7), json!("yes")]),

		Command::Domain::TerminalShow { terminal_id:7, preserve_focus:false }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(-1)]),

		Command::Domain::TerminalShow { terminal_id:0, preserve_focus:false }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::Terminal_Show, &[json!("7")]),

		Err("Argument terminal_id must be a number".to_string())
	);

	// --- terminal:hide: optional id default 0 ---
	assert_eq!(
		DecodeOk(Wire::Terminal_Hide, &[]),

		Command::Domain::TerminalHide { terminal_id:0 }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Hide, &[json!(7)]),

		Command::Domain::TerminalHide { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Hide, &[json!(-1)]),

		Command::Domain::TerminalHide { terminal_id:0 }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::Terminal_Hide, &[json!("7")]),

		Err("Argument terminal_id must be a number".to_string())
	);

	// --- localPty:createProcess carries the full positional vector verbatim
	// ---
	let PositionalCreate = vec![
		json!({ "shellLaunchConfig":{ "executable":"pwsh", "args":["-NoLogo"] } }),

		json!("C:/work"),

		json!(80),

		json!(24),

		json!(0),

		json!({ "LAND_TEST":"1" }),

		json!(null),

		json!({ "isFeatureTerminal":true }),

		json!(false),

		json!("workspace-1"),

		json!("land"),
	];

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Create_Process, &PositionalCreate),

		Command::Domain::LocalPTYCreateProcess {
			arguments:PositionalCreate.clone(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Create_Process, &[]),

		Command::Domain::LocalPTYCreateProcess { arguments:Vec::new() }
	);

	// --- localPty:resize carries object or positional arguments verbatim ---
	assert_eq!(
		DecodeOk(Wire::Local_PTY_Resize, &[]),

		Command::Domain::LocalPTYResize { arguments:Vec::new() }
	);

	let ObjectResize = vec![json!({ "id":7, "cols":120, "rows":40 })];

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Resize, &ObjectResize),

		Command::Domain::LocalPTYResize { arguments:ObjectResize.clone() }
	);

	let PositionalResize = vec![json!(7), json!(120), json!(40)];

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Resize, &PositionalResize),

		Command::Domain::LocalPTYResize { arguments:PositionalResize.clone() }
	);

	// --- localPty:setTerminalLayoutInfo: optional JSON payload ---
	assert_eq!(
		DecodeOk(Wire::Local_PTY_Set_Terminal_Layout_Info, &[]),

		Command::Domain::LocalPTYSetTerminalLayoutInfo { payload:Value::Null }
	);

	let Layout =
		json!({ "activeGroup":0, "tabs":[ { "id":1, "isActive":true } ] });

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Set_Terminal_Layout_Info, &[Layout.clone()]),

		Command::Domain::LocalPTYSetTerminalLayoutInfo { payload:Layout.clone() }
	);

	// --- literal localPty atoms: lenient ids, signals and defaults ---
	for (WireName, Expected) in [
		(
			Wire::Local_PTY_Get_CWD,

			Command::Domain::LocalPTYGetCWD { terminal_id:0 },
		),

		(
			Wire::Local_PTY_Get_Initial_CWD,

			Command::Domain::LocalPTYGetInitialCWD { terminal_id:0 },
		),

		(
			Wire::Local_PTY_Clear_Buffer,

			Command::Domain::LocalPTYClearBuffer { terminal_id:0 },
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!(-1)]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("7")]), Expected);
	}

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Get_CWD, &[json!(7)]),

		Command::Domain::LocalPTYGetCWD { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Get_Initial_CWD, &[json!(7), json!("extra")]),

		Command::Domain::LocalPTYGetInitialCWD { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Clear_Buffer, &[json!(7)]),

		Command::Domain::LocalPTYClearBuffer { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!("SIGINT")]),

		Command::Domain::LocalPTYSendSignal {
			terminal_id:7,
			signal:"SIGINT".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!(15)]),

		Command::Domain::LocalPTYSendSignal {
			terminal_id:7,
			signal:"15".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!(-15)]),

		Command::Domain::LocalPTYSendSignal {
			terminal_id:7,
			signal:String::new(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[]),

		Command::Domain::LocalPTYSendSignal {
			terminal_id:0,
			signal:String::new(),
		}
	);

	// --- wave-9 localPty relay rows: handler-lenient defaults ---
	for (Arguments, Expected) in [
		(Vec::new(), 0u64),

		(vec![json!("7")], 0),

		(vec![json!(-1)], 0),

		(vec![json!(1.5)], 0),

		(vec![json!(null)], 0),

		(vec![json!(7)], 7),
	] {
		assert_eq!(
			DecodeOk(Wire::Local_PTY_Start, &Arguments),

			Command::Domain::LocalPTYStart { terminal_id:Expected }
		);

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Free_Port_Kill_Process, &Arguments),

			Command::Domain::LocalPTYFreePortKillProcess { port:Expected }
		);
	}

	assert_eq!(
		DecodeOk(
			Wire::Local_PTY_Revive_Terminal_Processes,

			&[json!([{ "id":7 }]), json!("en-US")]
		),

		Command::Domain::LocalPTYReviveTerminalProcesses {
			arguments:vec![json!([{ "id":7 }]), json!("en-US")],
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Revive_Terminal_Processes, &[]),

		Command::Domain::LocalPTYReviveTerminalProcesses { arguments:Vec::new() }
	);

	for (Arguments, Expected) in [
		(Vec::new(), None),

		(vec![json!(null)], None),

		(vec![json!("7")], None),

		(vec![json!(1.5)], None),

		(vec![json!(-1)], Some(-1)),

		(vec![json!(7)], Some(7)),
	] {
		assert_eq!(
			DecodeOk(Wire::Local_PTY_Set_Active, &Arguments),

			Command::Domain::LocalPTYSetActive { terminal_id:Expected }
		);
	}

	for (Arguments, Expected) in [
		(Vec::new(), 0i64),

		(vec![json!(null)], 0),

		(vec![json!("7")], 0),

		(vec![json!(1.5)], 0),

		(vec![json!(-1)], -1),

		(vec![json!(7)], 7),
	] {
		assert_eq!(
			DecodeOk(Wire::Local_PTY_Set_Shell_Integration_Active, &Arguments),

			Command::Domain::LocalPTYSetShellIntegrationActive {
				terminal_id:Expected,
			}
		);
	}

	for (Arguments, ExpectedTerminal, ExpectedCWD) in [
		(Vec::new(), 0i64, String::new()),

		(vec![json!(-1)], -1, String::new()),

		(vec![json!("7"), json!("/tmp")], 0, "/tmp".to_string()),

		(vec![json!(7), json!(42)], 7, String::new()),

		(
			vec![json!(7), json!("/tmp/land"), json!("ignored")],

			7,

			"/tmp/land".to_string(),
		),
	] {
		assert_eq!(
			DecodeOk(Wire::Local_PTY_Set_CWD, &Arguments),

			Command::Domain::LocalPTYSetCWD {
				terminal_id:ExpectedTerminal,
				cwd:ExpectedCWD,
			}
		);
	}

	for (WireName, Payload) in [
		(
			Wire::Local_PTY_Set_Interacted,

			json!({ "id":7, "interactedWith":true }),
		),

		(
			Wire::Local_PTY_Shell_Execution_Start,

			json!({ "commandLine":"ls", "id":7 }),
		),

		(Wire::Local_PTY_Shell_Execution_End, json!({ "exitCode":0, "id":7 })),
	] {
		assert_eq!(
			DecodeOk(WireName, &[]),

			match WireName {
				Wire::Local_PTY_Set_Interacted => {
					Command::Domain::LocalPTYSetInteracted { payload:Value::Null }
				},

				Wire::Local_PTY_Shell_Execution_Start => {
					Command::Domain::LocalPTYShellExecutionStart {
						payload:Value::Null,
					}
				},

				_ =>
					Command::Domain::LocalPTYShellExecutionEnd {
						payload:Value::Null,
					},
			}
		);

		assert_eq!(
			DecodeOk(WireName, &[Payload.clone(), json!("ignored")]),

			match WireName {
				Wire::Local_PTY_Set_Interacted => {
					Command::Domain::LocalPTYSetInteracted { payload:Payload }
				},

				Wire::Local_PTY_Shell_Execution_Start => {
					Command::Domain::LocalPTYShellExecutionStart {
						payload:Payload,
					}
				},

				_ =>
					Command::Domain::LocalPTYShellExecutionEnd { payload:Payload },
			}
		);
	}

	for (Arguments, ExpectedTerminal, ExpectedProperty, ExpectedValue) in [
		(Vec::new(), 0u64, 0u64, String::new()),

		(vec![json!(7)], 7, 0, String::new()),

		(vec![json!(7), json!(2)], 7, 2, String::new()),

		(vec![json!(7), json!(2), json!(42)], 7, 2, String::new()),

		(
			vec![json!(-1), json!("2"), json!("build")],

			0,

			0,

			"build".to_string(),
		),

		(
			vec![json!(7), json!(2), json!("build"), json!("ignored")],

			7,

			2,

			"build".to_string(),
		),
	] {
		assert_eq!(
			DecodeOk(Wire::Local_PTY_Update_Property, &Arguments),

			Command::Domain::LocalPTYUpdateProperty {
				terminal_id:ExpectedTerminal,
				property_id:ExpectedProperty,
				value:ExpectedValue,
			}
		);
	}

	// --- runtime-dependent no-argument rows ignore extra arguments ---
	for (WireName, Expected) in [
		(
			Wire::Local_PTY_Get_Terminal_Layout_Info,

			Command::Domain::LocalPTYGetTerminalLayoutInfo,
		),

		(Wire::Local_PTY_List_Processes, Command::Domain::LocalPTYListProcesses),

		(
			Wire::Local_PTY_Serialize_Terminal_State,

			Command::Domain::LocalPTYSerializeTerminalState,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// The storage key name is not a wire and never decodes.
	assert_eq!(Decode::Fn::Fn::<Slice::Domain>("terminal:layoutInfo", &[]), Ok(None));
}

use crate::IPC::CommandRuntime::Slice;
