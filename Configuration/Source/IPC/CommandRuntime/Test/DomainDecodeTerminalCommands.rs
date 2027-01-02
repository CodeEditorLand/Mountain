//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDecodeTerminalCommands: typed decode for the process, window, localPty and terminal rows

#[test]
fn Fn() {
	use serde_json::{Value, json};
	use Store::Foundation::Vocabulary::IPC as Wire;

	use super::super::{Command, Decode};

	let DecodeOk = |WireName: &str, Arguments: &[Value]| {
		Decode::Fn::Fn::<Slice::Domain>(WireName, Arguments)
			.expect("decode ok")
			.expect("decoded")
	};

	// Every new wire decodes to a command whose `wire()` and descriptor agree
	// with the input wire.
	let Cases: [(&str, Vec<Value>); 56] = [
		(Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Acknowledge_Data_Event::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Clear_Buffer::Const, vec![json!(7)]),
		(
			Wire::IPC::Local_PTY::Create_Process::Const,
			vec![json!({ "shellLaunchConfig":{ "executable":"pwsh" } })],
		),
		(Wire::IPC::Local_PTY::Dispose::Const, vec![json!(7)]),
		(Wire::IPC::Local_PTY::Get_Backend_OS::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_CWD::Const, vec![json!(7)]),
		(Wire::IPC::Local_PTY::Get_Default_System_Shell::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_Environment::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_Initial_CWD::Const, vec![json!(7)]),
		(Wire::IPC::Local_PTY::Get_Latency::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_Performance_Marks::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_Profiles::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_Terminal_Layout_Info::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Get_WSL_Path::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Input::Const, vec![json!(7), json!("ls\r")]),
		(Wire::IPC::Local_PTY::List_Processes::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Orphan_Question_Reply::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Process_Binary::Const, vec![json!(7), json!("data")]),
		(Wire::IPC::Local_PTY::Reduce_Connection_Grace_Time::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Request_Detach_Instance::Const, Vec::new()),
		(
			Wire::IPC::Local_PTY::Resize::Const,
			vec![json!({ "id":7, "cols":120, "rows":40 })],
		),
		(Wire::IPC::Local_PTY::Send_Signal::Const, vec![json!(7), json!("SIGINT")]),
		(Wire::IPC::Local_PTY::Serialize_Terminal_State::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Set_Next_Command_ID::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Set_Parent_Window::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Set_Terminal_Layout_Info::Const, vec![json!({ "tabs":[] })]),
		(Wire::IPC::Local_PTY::Set_Unicode_Version::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Shutdown::Const, vec![json!(7)]),
		(Wire::IPC::Local_PTY::Shutdown_All::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Spawn::Const, vec![json!({ "shellPath":"pwsh" })]),
		(Wire::IPC::Local_PTY::Update_Icon::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Update_Title::Const, Vec::new()),
		(Wire::IPC::Local_PTY::Write::Const, vec![json!(7), json!("exit\r")]),
		(Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const, vec![json!(3000)]),
		(Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const, vec![json!([{ "id":7 }])]),
		(Wire::IPC::Local_PTY::Set_Active::Const, vec![json!(7)]),
		(Wire::IPC::Local_PTY::Set_CWD::Const, vec![json!(7), json!("/tmp/land")]),
		(Wire::IPC::Local_PTY::Set_Interacted::Const, vec![json!({ "id":7 })]),
		(Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const, vec![json!(7)]),
		(Wire::IPC::Local_PTY::Shell_Execution_End::Const, vec![json!({ "id":7 })]),
		(Wire::IPC::Local_PTY::Shell_Execution_Start::Const, vec![json!({ "id":7 })]),
		(Wire::IPC::Local_PTY::Start::Const, vec![json!(7)]),
		(
			Wire::IPC::Local_PTY::Update_Property::Const,
			vec![json!(7), json!(2), json!("build")],
		),
		(Wire::IPC::Process::Get_Arch::Const, Vec::new()),
		(Wire::IPC::Process::Get_CPU_Info::Const, Vec::new()),
		(Wire::IPC::Process::Get_Exec_Path::Const, Vec::new()),
		(Wire::IPC::Process::Get_Memory_Info::Const, Vec::new()),
		(Wire::IPC::Process::Get_PID::Const, Vec::new()),
		(Wire::IPC::Process::Get_Platform::Const, Vec::new()),
		(Wire::IPC::Terminal::Create::Const, vec![json!({ "shellPath":"pwsh" })]),
		(Wire::IPC::Terminal::Dispose::Const, vec![json!(7)]),
		(Wire::IPC::Terminal::Hide::Const, vec![json!(7)]),
		(Wire::IPC::Terminal::Send_Text::Const, vec![json!(7), json!("ls\r")]),
		(Wire::IPC::Terminal::Show::Const, vec![json!(7), json!(true)]),
		(Wire::IPC::Window::Get_Active_Window_Count::Const, Vec::new()),
	];

	for (WireName, Arguments) in Cases {
		let Decoded = DecodeOk(WireName, &Arguments);

		assert_eq!(Decoded.wire(), WireName);

		assert_eq!(Decoded.descriptor().wire, WireName);
	}

	// --- runtime-free no-argument rows ignore extra arguments ---
	for (WireName, Expected) in [
		(
			Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const,
			Command::Domain::LocalPTYAcceptDetachInstanceReply,
		),
		(
			Wire::IPC::Local_PTY::Acknowledge_Data_Event::Const,
			Command::Domain::LocalPTYAcknowledgeDataEvent,
		),
		(Wire::IPC::Local_PTY::Get_Backend_OS::Const, Command::Domain::LocalPTYGetBackendOS),
		(
			Wire::IPC::Local_PTY::Get_Default_System_Shell::Const,
			Command::Domain::LocalPTYGetDefaultSystemShell,
		),
		(
			Wire::IPC::Local_PTY::Get_Environment::Const,
			Command::Domain::LocalPTYGetEnvironment,
		),
		(Wire::IPC::Local_PTY::Get_Latency::Const, Command::Domain::LocalPTYGetLatency),
		(
			Wire::IPC::Local_PTY::Get_Performance_Marks::Const,
			Command::Domain::LocalPTYGetPerformanceMarks,
		),
		(Wire::IPC::Local_PTY::Get_Profiles::Const, Command::Domain::LocalPTYGetProfiles),
		(Wire::IPC::Local_PTY::Get_WSL_Path::Const, Command::Domain::LocalPTYGetWslPath),
		(
			Wire::IPC::Local_PTY::Orphan_Question_Reply::Const,
			Command::Domain::LocalPTYOrphanQuestionReply,
		),
		(
			Wire::IPC::Local_PTY::Reduce_Connection_Grace_Time::Const,
			Command::Domain::LocalPTYReduceConnectionGraceTime,
		),
		(
			Wire::IPC::Local_PTY::Request_Detach_Instance::Const,
			Command::Domain::LocalPTYRequestDetachInstance,
		),
		(
			Wire::IPC::Local_PTY::Set_Next_Command_ID::Const,
			Command::Domain::LocalPTYSetNextCommandID,
		),
		(
			Wire::IPC::Local_PTY::Set_Parent_Window::Const,
			Command::Domain::LocalPTYSetParentWindow,
		),
		(
			Wire::IPC::Local_PTY::Set_Unicode_Version::Const,
			Command::Domain::LocalPTYSetUnicodeVersion,
		),
		(Wire::IPC::Local_PTY::Shutdown_All::Const, Command::Domain::LocalPTYShutdownAll),
		(Wire::IPC::Local_PTY::Update_Icon::Const, Command::Domain::LocalPTYUpdateIcon),
		(Wire::IPC::Local_PTY::Update_Title::Const, Command::Domain::LocalPTYUpdateTitle),
		(Wire::IPC::Process::Get_Arch::Const, Command::Domain::ProcessGetArch),
		(Wire::IPC::Process::Get_CPU_Info::Const, Command::Domain::ProcessGetCPUInfo),
		(Wire::IPC::Process::Get_Exec_Path::Const, Command::Domain::ProcessGetExecPath),
		(Wire::IPC::Process::Get_Memory_Info::Const, Command::Domain::ProcessGetMemoryInfo),
		(Wire::IPC::Process::Get_PID::Const, Command::Domain::ProcessGetPID),
		(Wire::IPC::Process::Get_Platform::Const, Command::Domain::ProcessGetPlatform),
		(
			Wire::IPC::Window::Get_Active_Window_Count::Const,
			Command::Domain::WindowGetActiveWindowCount,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- terminal:create / localPty:spawn: optional JSON options ---
	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Create::Const, &[]),
		Command::Domain::TerminalCreate { options: Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Spawn::Const, &[]),
		Command::Domain::LocalPTYSpawn { options: Value::Null }
	);

	let Options = json!({ "args":["-NoLogo"], "shellPath":"pwsh" });

	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Create::Const, &[Options.clone()]),
		Command::Domain::TerminalCreate { options: Options.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Spawn::Const, &[Options.clone()]),
		Command::Domain::LocalPTYSpawn { options: Options.clone() }
	);

	// --- sendText family: required u64 id + optional string text ---
	let SendBuilders: [(&str, fn(u64, String) -> Command::Domain::Enum); 4] = [
		(Wire::IPC::Terminal::Send_Text::Const, |terminal_id, text| {
			Command::Domain::TerminalSendText { terminal_id, text }
		}),
		(Wire::IPC::Local_PTY::Input::Const, |terminal_id, text| {
			Command::Domain::LocalPTYInput { terminal_id, text }
		}),
		(Wire::IPC::Local_PTY::Process_Binary::Const, |terminal_id, text| {
			Command::Domain::LocalPTYProcessBinary { terminal_id, text }
		}),
		(Wire::IPC::Local_PTY::Write::Const, |terminal_id, text| {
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
			Decode::Fn::Fn::<Slice::Domain>(
				WireName,
				&[json!(-1), json!("ls\r")]
			),
			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(
				WireName,
				&[json!(7.5), json!("ls\r")]
			),
			Err("terminal:sendText requires terminal_id as first argument"
				.to_string())
		);

		// Malformed kinds are refused by the typed decoder itself.
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(
				WireName,
				&[json!("7"), json!("ls\r")]
			),
			Err("Argument terminal_id must be a number".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(7), json!(42)]),
			Err("Argument text must be a string".to_string())
		);
	}

	// --- dispose family: required u64 id ---
	let DisposeBuilders: [(&str, fn(u64) -> Command::Domain::Enum); 3] = [
		(Wire::IPC::Terminal::Dispose::Const, |terminal_id| {
			Command::Domain::TerminalDispose { terminal_id }
		}),
		(Wire::IPC::Local_PTY::Dispose::Const, |terminal_id| {
			Command::Domain::LocalPTYDispose { terminal_id }
		}),
		(Wire::IPC::Local_PTY::Shutdown::Const, |terminal_id| {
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
		DecodeOk(Wire::IPC::Terminal::Show::Const, &[]),
		Command::Domain::TerminalShow { terminal_id: 0, preserve_focus: false }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Show::Const, &[json!(7)]),
		Command::Domain::TerminalShow { terminal_id: 7, preserve_focus: false }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Show::Const, &[json!(7), json!(true)]),
		Command::Domain::TerminalShow { terminal_id: 7, preserve_focus: true }
	);

	// Optional non-bool flags and non-u64 numbers fall back to the handler
	// defaults (`false`, `0`).
	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Show::Const, &[json!(7), json!("yes")]),
		Command::Domain::TerminalShow { terminal_id: 7, preserve_focus: false }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Show::Const, &[json!(-1)]),
		Command::Domain::TerminalShow { terminal_id: 0, preserve_focus: false }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Terminal::Show::Const, &[json!("7")]),
		Err("Argument terminal_id must be a number".to_string())
	);

	// --- terminal:hide: optional id default 0 ---
	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Hide::Const, &[]),
		Command::Domain::TerminalHide { terminal_id: 0 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Hide::Const, &[json!(7)]),
		Command::Domain::TerminalHide { terminal_id: 7 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Terminal::Hide::Const, &[json!(-1)]),
		Command::Domain::TerminalHide { terminal_id: 0 }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Terminal::Hide::Const, &[json!("7")]),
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
		DecodeOk(Wire::IPC::Local_PTY::Create_Process::Const, &PositionalCreate),
		Command::Domain::LocalPTYCreateProcess {
			arguments: PositionalCreate.clone(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Create_Process::Const, &[]),
		Command::Domain::LocalPTYCreateProcess { arguments: Vec::new() }
	);

	// --- localPty:resize carries object or positional arguments verbatim ---
	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Resize::Const, &[]),
		Command::Domain::LocalPTYResize { arguments: Vec::new() }
	);

	let ObjectResize = vec![json!({ "id":7, "cols":120, "rows":40 })];

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Resize::Const, &ObjectResize),
		Command::Domain::LocalPTYResize { arguments: ObjectResize.clone() }
	);

	let PositionalResize = vec![json!(7), json!(120), json!(40)];

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Resize::Const, &PositionalResize),
		Command::Domain::LocalPTYResize { arguments: PositionalResize.clone() }
	);

	// --- localPty:setTerminalLayoutInfo: optional JSON payload ---
	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Set_Terminal_Layout_Info::Const, &[]),
		Command::Domain::LocalPTYSetTerminalLayoutInfo { payload: Value::Null }
	);

	let Layout =
		json!({ "activeGroup":0, "tabs":[ { "id":1, "isActive":true } ] });

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Set_Terminal_Layout_Info::Const, &[Layout.clone()]),
		Command::Domain::LocalPTYSetTerminalLayoutInfo {
			payload: Layout.clone()
		}
	);

	// --- literal localPty atoms: lenient ids, signals and defaults ---
	for (WireName, Expected) in [
		(
			Wire::IPC::Local_PTY::Get_CWD::Const,
			Command::Domain::LocalPTYGetCWD { terminal_id: 0 },
		),
		(
			Wire::IPC::Local_PTY::Get_Initial_CWD::Const,
			Command::Domain::LocalPTYGetInitialCWD { terminal_id: 0 },
		),
		(
			Wire::IPC::Local_PTY::Clear_Buffer::Const,
			Command::Domain::LocalPTYClearBuffer { terminal_id: 0 },
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!(-1)]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("7")]), Expected);
	}

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Get_CWD::Const, &[json!(7)]),
		Command::Domain::LocalPTYGetCWD { terminal_id: 7 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Get_Initial_CWD::Const, &[json!(7), json!("extra")]),
		Command::Domain::LocalPTYGetInitialCWD { terminal_id: 7 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Clear_Buffer::Const, &[json!(7)]),
		Command::Domain::LocalPTYClearBuffer { terminal_id: 7 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), json!("SIGINT")]),
		Command::Domain::LocalPTYSendSignal {
			terminal_id: 7,
			signal: "SIGINT".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), json!(15)]),
		Command::Domain::LocalPTYSendSignal {
			terminal_id: 7,
			signal: "15".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), json!(-15)]),
		Command::Domain::LocalPTYSendSignal {
			terminal_id: 7,
			signal: String::new(),
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[]),
		Command::Domain::LocalPTYSendSignal {
			terminal_id: 0,
			signal: String::new(),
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
			DecodeOk(Wire::IPC::Local_PTY::Start::Const, &Arguments),
			Command::Domain::LocalPTYStart { terminal_id: Expected }
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const, &Arguments),
			Command::Domain::LocalPTYFreePortKillProcess { port: Expected }
		);
	}

	assert_eq!(
		DecodeOk(
			Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const,
			&[json!([{ "id":7 }]), json!("en-US")]
		),
		Command::Domain::LocalPTYReviveTerminalProcesses {
			arguments: vec![json!([{ "id":7 }]), json!("en-US")],
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const, &[]),
		Command::Domain::LocalPTYReviveTerminalProcesses {
			arguments: Vec::new()
		}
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
			DecodeOk(Wire::IPC::Local_PTY::Set_Active::Const, &Arguments),
			Command::Domain::LocalPTYSetActive { terminal_id: Expected }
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
			DecodeOk(Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const, &Arguments),
			Command::Domain::LocalPTYSetShellIntegrationActive {
				terminal_id: Expected,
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
			DecodeOk(Wire::IPC::Local_PTY::Set_CWD::Const, &Arguments),
			Command::Domain::LocalPTYSetCWD {
				terminal_id: ExpectedTerminal,
				cwd: ExpectedCWD,
			}
		);
	}

	for (WireName, Payload) in [
		(
			Wire::IPC::Local_PTY::Set_Interacted::Const,
			json!({ "id":7, "interactedWith":true }),
		),
		(
			Wire::IPC::Local_PTY::Shell_Execution_Start::Const,
			json!({ "commandLine":"ls", "id":7 }),
		),
		(Wire::IPC::Local_PTY::Shell_Execution_End::Const, json!({ "exitCode":0, "id":7 })),
	] {
		assert_eq!(
			DecodeOk(WireName, &[]),
			match WireName {
				Wire::IPC::Local_PTY::Set_Interacted::Const => {
					Command::Domain::LocalPTYSetInteracted {
						payload: Value::Null,
					}
				},

				Wire::IPC::Local_PTY::Shell_Execution_Start::Const => {
					Command::Domain::LocalPTYShellExecutionStart {
						payload: Value::Null,
					}
				},

				_ =>
					Command::Domain::LocalPTYShellExecutionEnd {
						payload: Value::Null,
					},
			}
		);

		assert_eq!(
			DecodeOk(WireName, &[Payload.clone(), json!("ignored")]),
			match WireName {
				Wire::IPC::Local_PTY::Set_Interacted::Const => {
					Command::Domain::LocalPTYSetInteracted { payload: Payload }
				},

				Wire::IPC::Local_PTY::Shell_Execution_Start::Const => {
					Command::Domain::LocalPTYShellExecutionStart {
						payload: Payload,
					}
				},

				_ =>
					Command::Domain::LocalPTYShellExecutionEnd {
						payload: Payload
					},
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
			DecodeOk(Wire::IPC::Local_PTY::Update_Property::Const, &Arguments),
			Command::Domain::LocalPTYUpdateProperty {
				terminal_id: ExpectedTerminal,
				property_id: ExpectedProperty,
				value: ExpectedValue,
			}
		);
	}

	// --- runtime-dependent no-argument rows ignore extra arguments ---
	for (WireName, Expected) in [
		(
			Wire::IPC::Local_PTY::Get_Terminal_Layout_Info::Const,
			Command::Domain::LocalPTYGetTerminalLayoutInfo,
		),
		(
			Wire::IPC::Local_PTY::List_Processes::Const,
			Command::Domain::LocalPTYListProcesses,
		),
		(
			Wire::IPC::Local_PTY::Serialize_Terminal_State::Const,
			Command::Domain::LocalPTYSerializeTerminalState,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// The storage key name is not a wire and never decodes.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>("terminal:layoutInfo", &[]),
		Ok(None)
	);
}

use crate::IPC::CommandRuntime::Slice;