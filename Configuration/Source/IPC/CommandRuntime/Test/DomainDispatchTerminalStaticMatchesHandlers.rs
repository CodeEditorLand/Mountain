//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchTerminalStaticMatchesHandlers: detached process, window and localPty parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};
		use Store::Foundation::{
			Discard::{Ack, Reason},
			Vocabulary::IPC as Wire,
		};

		use crate::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::{
			LocalPTYGetDefaultShell::Fn as LocalPTYGetDefaultShell,
			LocalPTYGetEnvironment::Fn as LocalPTYGetEnvironment,
			LocalPTYGetProfiles::Fn as LocalPTYGetProfiles,
		};
		use super::super::Dispatch;

		// Runtime-free rows answer through the detached entry point and match
		// the existing handler or inline arm for every deterministic value.
		for (WireName, Expected) in [
			(
				Wire::Process::Get_Platform::Const,
				json!(match std::env::consts::OS {
					"windows" => "win32",
					"macos" => "darwin",
					_ => "linux",
				}),
			),
			(
				Wire::Process::Get_Arch::Const,
				json!(match std::env::consts::ARCH {
					"x86_64" => "x64",
					"aarch64" => "arm64",
					"x86" => "ia32",
					_ => "x64",
				}),
			),
			(Wire::Process::Get_PID::Const, json!(std::process::id())),
			(
				Wire::Process::Get_Exec_Path::Const,
				json!(
					std::env::current_exe()
						.unwrap_or_default()
						.to_string_lossy()
						.into_owned()
				),
			),
			(
				Wire::Process::Get_CPU_Info::Const,
				json!([{
					"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
					"speed": 0u32,
					"times": { "idle": 0u64, "irq": 0u64, "nice": 0u64, "sys": 0u64, "user": 0u64 },
				}]),
			),
			(Wire::Window::Get_Active_Window_Count::Const, json!(1)),
			(
				Wire::Local_PTY::Get_Profiles::Const,
				LocalPTYGetProfiles().await.expect("profiles"),
			),
			(
				Wire::Local_PTY::Get_Default_System_Shell::Const,
				LocalPTYGetDefaultShell().await.expect("default shell"),
			),
			(
				Wire::Local_PTY::Get_Environment::Const,
				LocalPTYGetEnvironment().await.expect("environment"),
			),
			(
				Wire::Local_PTY::Get_Backend_OS::Const,
				json!(if cfg!(target_os = "macos") {
					1
				} else if cfg!(target_os = "windows") {
					3
				} else {
					2
				}),
			),
			(Wire::Local_PTY::Get_Latency::Const, json!([])),
			(Wire::Local_PTY::Get_Performance_Marks::Const, json!([])),
		] {
			let Expected = Ok(Expected);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(WireName, &[]).await,
				Some(Expected.clone()),
				"{WireName} with no arguments"
			);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(
					WireName,
					&[json!({ "ignored":true }), json!(7)]
				)
				.await,
				Some(Expected),
				"{WireName} ignores positional arguments"
			);
		}

		// process:getMemoryInfo is resident-set dependent, so assert the
		// Electron-shaped contract instead of a fixed number.
		let Memory = Dispatch::Try::Fn::<Slice::Domain>(
			Wire::Process::Get_Memory_Info::Const,
			&[],
		)
		.await
		.expect("memory info is dispatched")
		.expect("memory info succeeds");

		let Object = Memory.as_object().expect("memory info object");

		assert_eq!(Object.len(), 4);

		let WorkingSet = Object
			.get("workingSetSize")
			.and_then(Value::as_u64)
			.expect("workingSetSize is an unsigned integer");

		assert_eq!(
			Object.get("peakWorkingSetSize").and_then(Value::as_u64),
			Some(WorkingSet)
		);

		assert_eq!(
			Object.get("privateBytes").and_then(Value::as_u64),
			Some(WorkingSet)
		);

		assert_eq!(Object.get("sharedBytes").and_then(Value::as_u64), Some(0));

		// Every localPty ack row returns the same typed null acknowledgement
		// the terminal router produces.
		let AckNull =
			Ack::Fn(Reason::DiscardReasonRow::New("Terminal:TerminalRouter"));

		assert_eq!(AckNull, Ok(Value::Null));

		for WireName in [
			Wire::Local_PTY::Acknowledge_Data_Event::Const,
			Wire::Local_PTY::Orphan_Question_Reply::Const,
			Wire::Local_PTY::Reduce_Connection_Grace_Time::Const,
			Wire::Local_PTY::Update_Icon::Const,
			Wire::Local_PTY::Update_Title::Const,
		] {
			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(WireName, &[]).await,
				Some(Ok(Value::Null)),
				"{WireName} with no arguments"
			);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(
					WireName,
					&[json!({ "ignored":true })]
				)
				.await,
				Some(Ok(Value::Null)),
				"{WireName} ignores positional arguments"
			);
		}

		// Runtime-dependent terminal and localPty rows stay on the legacy
		// dispatcher when no runtime is threaded in.
		for (WireName, Arguments) in [
			(Wire::Terminal::Create::Const, vec![]),
			(Wire::Terminal::Send_Text::Const, vec![json!(1), json!("x")]),
			(Wire::Terminal::Dispose::Const, vec![json!(1)]),
			(Wire::Terminal::Show::Const, vec![]),
			(Wire::Terminal::Hide::Const, vec![]),
			(Wire::Local_PTY::Input::Const, vec![json!(1), json!("x")]),
			(Wire::Local_PTY::Write::Const, vec![json!(1), json!("x")]),
			(
				Wire::Local_PTY::Process_Binary::Const,
				vec![json!(1), json!("x")],
			),
			(Wire::Local_PTY::Dispose::Const, vec![json!(1)]),
			(Wire::Local_PTY::Shutdown::Const, vec![json!(1)]),
			(Wire::Local_PTY::Spawn::Const, vec![]),
			(Wire::Local_PTY::Create_Process::Const, vec![]),
			(Wire::Local_PTY::Get_Terminal_Layout_Info::Const, vec![]),
			(Wire::Local_PTY::List_Processes::Const, vec![]),
			(Wire::Local_PTY::Serialize_Terminal_State::Const, vec![]),
			(Wire::Local_PTY::Set_Terminal_Layout_Info::Const, vec![]),
			(Wire::Local_PTY::Resize::Const, vec![]),
			(Wire::Local_PTY::Free_Port_Kill_Process::Const, vec![json!(3000)]),
			(Wire::Local_PTY::Revive_Terminal_Processes::Const, vec![]),
			(Wire::Local_PTY::Set_Active::Const, vec![json!(1)]),
			(Wire::Local_PTY::Set_CWD::Const, vec![json!(1), json!("/tmp")]),
			(Wire::Local_PTY::Set_Interacted::Const, vec![json!({ "id":1 })]),
			(
				Wire::Local_PTY::Set_Shell_Integration_Active::Const,
				vec![json!(1)],
			),
			(
				Wire::Local_PTY::Shell_Execution_End::Const,
				vec![json!({ "id":1 })],
			),
			(
				Wire::Local_PTY::Shell_Execution_Start::Const,
				vec![json!({ "id":1 })],
			),
			(Wire::Local_PTY::Start::Const, vec![json!(1)]),
			(
				Wire::Local_PTY::Update_Property::Const,
				vec![json!(1), json!(2), json!("build")],
			),
		] {
			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(WireName, &Arguments).await,
				None,
				"{WireName} must stay on the legacy dispatcher when detached"
			);
		}
	});
}

use crate::IPC::CommandRuntime::Slice;
