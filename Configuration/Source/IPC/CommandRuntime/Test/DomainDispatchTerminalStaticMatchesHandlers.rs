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
				Wire::Process_Get_Platform,
				json!(match std::env::consts::OS {
					"windows" => "win32",
					"macos" => "darwin",
					_ => "linux",
				}),
			),
			(
				Wire::Process_Get_Arch,
				json!(match std::env::consts::ARCH {
					"x86_64" => "x64",
					"aarch64" => "arm64",
					"x86" => "ia32",
					_ => "x64",
				}),
			),
			(Wire::Process_Get_PID, json!(std::process::id())),
			(
				Wire::Process_Get_Exec_Path,
				json!(
					std::env::current_exe()
						.unwrap_or_default()
						.to_string_lossy()
						.into_owned()
				),
			),
			(
				Wire::Process_Get_CPU_Info,
				json!([{
					"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
					"speed": 0u32,
					"times": { "idle": 0u64, "irq": 0u64, "nice": 0u64, "sys": 0u64, "user": 0u64 },
				}]),
			),
			(Wire::Window_Get_Active_Window_Count, json!(1)),
			(
				Wire::Local_PTY_Get_Profiles,
				LocalPTYGetProfiles().await.expect("profiles"),
			),
			(
				Wire::Local_PTY_Get_Default_System_Shell,
				LocalPTYGetDefaultShell().await.expect("default shell"),
			),
			(
				Wire::Local_PTY_Get_Environment,
				LocalPTYGetEnvironment().await.expect("environment"),
			),
			(
				Wire::Local_PTY_Get_Backend_OS,
				json!(if cfg!(target_os = "macos") {
					1
				} else if cfg!(target_os = "windows") {
					3
				} else {
					2
				}),
			),
			(Wire::Local_PTY_Get_Latency, json!([])),
			(Wire::Local_PTY_Get_Performance_Marks, json!([])),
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
			Wire::Process_Get_Memory_Info,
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
			Wire::Local_PTY_Acknowledge_Data_Event,
			Wire::Local_PTY_Orphan_Question_Reply,
			Wire::Local_PTY_Reduce_Connection_Grace_Time,
			Wire::Local_PTY_Update_Icon,
			Wire::Local_PTY_Update_Title,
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
			(Wire::Terminal_Create, vec![]),
			(Wire::Terminal_Send_Text, vec![json!(1), json!("x")]),
			(Wire::Terminal_Dispose, vec![json!(1)]),
			(Wire::Terminal_Show, vec![]),
			(Wire::Terminal_Hide, vec![]),
			(Wire::Local_PTY_Input, vec![json!(1), json!("x")]),
			(Wire::Local_PTY_Write, vec![json!(1), json!("x")]),
			(Wire::Local_PTY_Process_Binary, vec![json!(1), json!("x")]),
			(Wire::Local_PTY_Dispose, vec![json!(1)]),
			(Wire::Local_PTY_Shutdown, vec![json!(1)]),
			(Wire::Local_PTY_Spawn, vec![]),
			(Wire::Local_PTY_Create_Process, vec![]),
			(Wire::Local_PTY_Get_Terminal_Layout_Info, vec![]),
			(Wire::Local_PTY_List_Processes, vec![]),
			(Wire::Local_PTY_Serialize_Terminal_State, vec![]),
			(Wire::Local_PTY_Set_Terminal_Layout_Info, vec![]),
			(Wire::Local_PTY_Resize, vec![]),
			(Wire::Local_PTY_Free_Port_Kill_Process, vec![json!(3000)]),
			(Wire::Local_PTY_Revive_Terminal_Processes, vec![]),
			(Wire::Local_PTY_Set_Active, vec![json!(1)]),
			(Wire::Local_PTY_Set_CWD, vec![json!(1), json!("/tmp")]),
			(Wire::Local_PTY_Set_Interacted, vec![json!({ "id":1 })]),
			(Wire::Local_PTY_Set_Shell_Integration_Active, vec![json!(1)]),
			(Wire::Local_PTY_Shell_Execution_End, vec![json!({ "id":1 })]),
			(Wire::Local_PTY_Shell_Execution_Start, vec![json!({ "id":1 })]),
			(Wire::Local_PTY_Start, vec![json!(1)]),
			(
				Wire::Local_PTY_Update_Property,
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
