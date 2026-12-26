//! # LibraryMountain::IPC::ReactorDomainCommands::Test::DecodeTerminalCommands: typed decode for the process, window, localPty and terminal rows

#[test]
fn Fn() {
	use serde_json::{Value, json};
	use Store::Foundation::Vocabulary::IPC as Wire;

	use super::super::{Command, Decode};

	let DecodeOk = |WireName:&str, Arguments:&[Value]| {
		Decode::Fn::Fn(WireName, Arguments)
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
		(Wire::Local_PTY_Get_Cwd, vec![json!(7)]),
		(Wire::Local_PTY_Get_Default_System_Shell, Vec::new()),
		(Wire::Local_PTY_Get_Environment, Vec::new()),
		(Wire::Local_PTY_Get_Initial_Cwd, vec![json!(7)]),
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
		(Wire::Local_PTY_Set_Cwd, vec![json!(7), json!("/tmp/land")]),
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
		(Wire::Process_Get_Pid, Vec::new()),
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
			Command::Enum::LocalPtyAcceptDetachInstanceReply,
		),
		(
			Wire::Local_PTY_Acknowledge_Data_Event,
			Command::Enum::LocalPtyAcknowledgeDataEvent,
		),
		(Wire::Local_PTY_Get_Backend_OS, Command::Enum::LocalPtyGetBackendOS),
		(
			Wire::Local_PTY_Get_Default_System_Shell,
			Command::Enum::LocalPtyGetDefaultSystemShell,
		),
		(
			Wire::Local_PTY_Get_Environment,
			Command::Enum::LocalPtyGetEnvironment,
		),
		(Wire::Local_PTY_Get_Latency, Command::Enum::LocalPtyGetLatency),
		(
			Wire::Local_PTY_Get_Performance_Marks,
			Command::Enum::LocalPtyGetPerformanceMarks,
		),
		(Wire::Local_PTY_Get_Profiles, Command::Enum::LocalPtyGetProfiles),
		(Wire::Local_PTY_Get_WSL_Path, Command::Enum::LocalPtyGetWslPath),
		(
			Wire::Local_PTY_Orphan_Question_Reply,
			Command::Enum::LocalPtyOrphanQuestionReply,
		),
		(
			Wire::Local_PTY_Reduce_Connection_Grace_Time,
			Command::Enum::LocalPtyReduceConnectionGraceTime,
		),
		(
			Wire::Local_PTY_Request_Detach_Instance,
			Command::Enum::LocalPtyRequestDetachInstance,
		),
		(
			Wire::Local_PTY_Set_Next_Command_ID,
			Command::Enum::LocalPtySetNextCommandId,
		),
		(
			Wire::Local_PTY_Set_Parent_Window,
			Command::Enum::LocalPtySetParentWindow,
		),
		(
			Wire::Local_PTY_Set_Unicode_Version,
			Command::Enum::LocalPtySetUnicodeVersion,
		),
		(Wire::Local_PTY_Shutdown_All, Command::Enum::LocalPtyShutdownAll),
		(Wire::Local_PTY_Update_Icon, Command::Enum::LocalPtyUpdateIcon),
		(Wire::Local_PTY_Update_Title, Command::Enum::LocalPtyUpdateTitle),
		(Wire::Process_Get_Arch, Command::Enum::ProcessGetArch),
		(Wire::Process_Get_CPU_Info, Command::Enum::ProcessGetCpuInfo),
		(Wire::Process_Get_Exec_Path, Command::Enum::ProcessGetExecPath),
		(Wire::Process_Get_Memory_Info, Command::Enum::ProcessGetMemoryInfo),
		(Wire::Process_Get_Pid, Command::Enum::ProcessGetPid),
		(Wire::Process_Get_Platform, Command::Enum::ProcessGetPlatform),
		(
			Wire::Window_Get_Active_Window_Count,
			Command::Enum::WindowGetActiveWindowCount,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- terminal:create / localPty:spawn: optional JSON options ---
	assert_eq!(
		DecodeOk(Wire::Terminal_Create, &[]),
		Command::Enum::TerminalCreate { options:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Spawn, &[]),
		Command::Enum::LocalPtySpawn { options:Value::Null }
	);

	let Options = json!({ "args":["-NoLogo"], "shellPath":"pwsh" });

	assert_eq!(
		DecodeOk(Wire::Terminal_Create, &[Options.clone()]),
		Command::Enum::TerminalCreate { options:Options.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Spawn, &[Options.clone()]),
		Command::Enum::LocalPtySpawn { options:Options.clone() }
	);

	// --- sendText family: required u64 id + optional string text ---
	let SendBuilders:[(&str, fn(u64, String) -> Command::Enum); 4] = [
		(Wire::Terminal_Send_Text, |terminal_id, text| {
			Command::Enum::TerminalSendText { terminal_id, text }
		}),
		(Wire::Local_PTY_Input, |terminal_id, text| {
			Command::Enum::LocalPtyInput { terminal_id, text }
		}),
		(Wire::Local_PTY_Process_Binary, |terminal_id, text| {
			Command::Enum::LocalPtyProcessBinary { terminal_id, text }
		}),
		(Wire::Local_PTY_Write, |terminal_id, text| {
			Command::Enum::LocalPtyWrite { terminal_id, text }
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
			Decode::Fn::Fn(WireName, &[]),
			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!(-1), json!("ls\r")]),
			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!(7.5), json!("ls\r")]),
			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		// Malformed kinds are refused by the typed decoder itself.
		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!("7"), json!("ls\r")]),
			Err("Argument terminal_id must be a number".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!(7), json!(42)]),
			Err("Argument text must be a string".to_string())
		);
	}

	// --- dispose family: required u64 id ---
	let DisposeBuilders:[(&str, fn(u64) -> Command::Enum); 3] = [
		(Wire::Terminal_Dispose, |terminal_id| {
			Command::Enum::TerminalDispose { terminal_id }
		}),
		(Wire::Local_PTY_Dispose, |terminal_id| {
			Command::Enum::LocalPtyDispose { terminal_id }
		}),
		(Wire::Local_PTY_Shutdown, |terminal_id| {
			Command::Enum::LocalPtyShutdown { terminal_id }
		}),
	];

	for (WireName, Build) in DisposeBuilders {
		assert_eq!(DecodeOk(WireName, &[json!(7)]), Build(7));

		assert_eq!(
			Decode::Fn::Fn(WireName, &[]),
			Err("terminal:dispose requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!(-1)]),
			Err("terminal:dispose requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!("7")]),
			Err("Argument terminal_id must be a number".to_string())
		);
	}

	// --- terminal:show: optional id default 0 + optional bool default false
	// ---
	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[]),
		Command::Enum::TerminalShow { terminal_id:0, preserve_focus:false }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(7)]),
		Command::Enum::TerminalShow { terminal_id:7, preserve_focus:false }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(7), json!(true)]),
		Command::Enum::TerminalShow { terminal_id:7, preserve_focus:true }
	);

	// Optional non-bool flags and non-u64 numbers fall back to the handler
	// defaults (`false`, `0`).
	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(7), json!("yes")]),
		Command::Enum::TerminalShow { terminal_id:7, preserve_focus:false }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Show, &[json!(-1)]),
		Command::Enum::TerminalShow { terminal_id:0, preserve_focus:false }
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Terminal_Show, &[json!("7")]),
		Err("Argument terminal_id must be a number".to_string())
	);

	// --- terminal:hide: optional id default 0 ---
	assert_eq!(
		DecodeOk(Wire::Terminal_Hide, &[]),
		Command::Enum::TerminalHide { terminal_id:0 }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Hide, &[json!(7)]),
		Command::Enum::TerminalHide { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Terminal_Hide, &[json!(-1)]),
		Command::Enum::TerminalHide { terminal_id:0 }
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Terminal_Hide, &[json!("7")]),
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
		Command::Enum::LocalPtyCreateProcess {
			arguments:PositionalCreate.clone(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Create_Process, &[]),
		Command::Enum::LocalPtyCreateProcess { arguments:Vec::new() }
	);

	// --- localPty:resize carries object or positional arguments verbatim ---
	assert_eq!(
		DecodeOk(Wire::Local_PTY_Resize, &[]),
		Command::Enum::LocalPtyResize { arguments:Vec::new() }
	);

	let ObjectResize = vec![json!({ "id":7, "cols":120, "rows":40 })];

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Resize, &ObjectResize),
		Command::Enum::LocalPtyResize { arguments:ObjectResize.clone() }
	);

	let PositionalResize = vec![json!(7), json!(120), json!(40)];

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Resize, &PositionalResize),
		Command::Enum::LocalPtyResize { arguments:PositionalResize.clone() }
	);

	// --- localPty:setTerminalLayoutInfo: optional JSON payload ---
	assert_eq!(
		DecodeOk(Wire::Local_PTY_Set_Terminal_Layout_Info, &[]),
		Command::Enum::LocalPtySetTerminalLayoutInfo { payload:Value::Null }
	);

	let Layout =
		json!({ "activeGroup":0, "tabs":[ { "id":1, "isActive":true } ] });

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Set_Terminal_Layout_Info, &[Layout.clone()]),
		Command::Enum::LocalPtySetTerminalLayoutInfo { payload:Layout.clone() }
	);

	// --- literal localPty atoms: lenient ids, signals and defaults ---
	for (WireName, Expected) in [
		(
			Wire::Local_PTY_Get_Cwd,
			Command::Enum::LocalPtyGetCwd { terminal_id:0 },
		),
		(
			Wire::Local_PTY_Get_Initial_Cwd,
			Command::Enum::LocalPtyGetInitialCwd { terminal_id:0 },
		),
		(
			Wire::Local_PTY_Clear_Buffer,
			Command::Enum::LocalPtyClearBuffer { terminal_id:0 },
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!(-1)]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("7")]), Expected);
	}

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Get_Cwd, &[json!(7)]),
		Command::Enum::LocalPtyGetCwd { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Get_Initial_Cwd, &[json!(7), json!("extra")]),
		Command::Enum::LocalPtyGetInitialCwd { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Clear_Buffer, &[json!(7)]),
		Command::Enum::LocalPtyClearBuffer { terminal_id:7 }
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!("SIGINT")]),
		Command::Enum::LocalPtySendSignal {
			terminal_id:7,
			signal:"SIGINT".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!(15)]),
		Command::Enum::LocalPtySendSignal {
			terminal_id:7,
			signal:"15".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!(-15)]),
		Command::Enum::LocalPtySendSignal {
			terminal_id:7,
			signal:String::new(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Send_Signal, &[]),
		Command::Enum::LocalPtySendSignal {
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
			Command::Enum::LocalPtyStart { terminal_id:Expected }
		);

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Free_Port_Kill_Process, &Arguments),
			Command::Enum::LocalPtyFreePortKillProcess { port:Expected }
		);
	}

	assert_eq!(
		DecodeOk(
			Wire::Local_PTY_Revive_Terminal_Processes,
			&[json!([{ "id":7 }]), json!("en-US")]
		),
		Command::Enum::LocalPtyReviveTerminalProcesses {
			arguments:vec![json!([{ "id":7 }]), json!("en-US")],
		}
	);

	assert_eq!(
		DecodeOk(Wire::Local_PTY_Revive_Terminal_Processes, &[]),
		Command::Enum::LocalPtyReviveTerminalProcesses { arguments:Vec::new() }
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
			Command::Enum::LocalPtySetActive { terminal_id:Expected }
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
			Command::Enum::LocalPtySetShellIntegrationActive {
				terminal_id:Expected,
			}
		);
	}

	for (Arguments, ExpectedTerminal, ExpectedCwd) in [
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
			DecodeOk(Wire::Local_PTY_Set_Cwd, &Arguments),
			Command::Enum::LocalPtySetCwd {
				terminal_id:ExpectedTerminal,
				cwd:ExpectedCwd,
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
					Command::Enum::LocalPtySetInteracted { payload:Value::Null }
				},

				Wire::Local_PTY_Shell_Execution_Start => {
					Command::Enum::LocalPtyShellExecutionStart {
						payload:Value::Null,
					}
				},

				_ =>
					Command::Enum::LocalPtyShellExecutionEnd {
						payload:Value::Null,
					},
			}
		);

		assert_eq!(
			DecodeOk(WireName, &[Payload.clone(), json!("ignored")]),
			match WireName {
				Wire::Local_PTY_Set_Interacted => {
					Command::Enum::LocalPtySetInteracted { payload:Payload }
				},

				Wire::Local_PTY_Shell_Execution_Start => {
					Command::Enum::LocalPtyShellExecutionStart {
						payload:Payload,
					}
				},

				_ =>
					Command::Enum::LocalPtyShellExecutionEnd { payload:Payload },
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
			Command::Enum::LocalPtyUpdateProperty {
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
			Command::Enum::LocalPtyGetTerminalLayoutInfo,
		),
		(Wire::Local_PTY_List_Processes, Command::Enum::LocalPtyListProcesses),
		(
			Wire::Local_PTY_Serialize_Terminal_State,
			Command::Enum::LocalPtySerializeTerminalState,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// The storage key name is not a wire and never decodes.
	assert_eq!(Decode::Fn::Fn("terminal:layoutInfo", &[]), Ok(None));
}
