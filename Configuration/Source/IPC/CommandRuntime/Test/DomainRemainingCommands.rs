//! # LibraryMountain::IPC::CommandRuntime::Test::DomainRemainingCommands: typed decode, descriptor and plan coverage for the remaining native wires

#[test]
fn Fn() {
	super::Support::Run(async {
		use Reactor::Capability::{Capability, Route};
		use serde_json::{Value, json};
		use Store::Foundation::Vocabulary::IPC as Wire;

		use crate::IPC::CommandDescriptor::{All::Domain as All, Find};
		use super::super::{
			Command,
			Decode,
			Dispatch,
			ExecutionContext,
			Plan as CommandPlan,
			Runtime,
		};

		let DecodeOk = |WireName: &str, Arguments: &[Value]| {
			Decode::Remaining::Decode(WireName, Arguments)
				.expect("remaining decode ok")
				.expect("remaining wire decodes")
		};

		// --- typed decode for every new wire ---
		let Cases: [(&str, Vec<Value>, Command::Domain::Enum); 56] = [
			(
				Wire::IPC::Commands::Execute::Const,
				vec![
					json!("workbench.action.openSettings"),
					json!("editor.fontSize"),
					json!({ "nested":true }),
				],
				Command::Domain::CommandsExecute {
					command_id: "workbench.action.openSettings".to_string(),
					arguments: vec![
						json!("editor.fontSize"),
						json!({ "nested":true }),
					],
				},
			),
			(
				Wire::IPC::Commands::Execute_Command::Const,
				vec![json!("workbench.action.reloadWindow")],
				Command::Domain::CommandsExecuteCommand {
					command_id: "workbench.action.reloadWindow".to_string(),
					arguments: Vec::new(),
				},
			),
			(
				Wire::IPC::Themes::Set::Const,
				vec![json!("Default Dark Modern")],
				Command::Domain::ThemesSet {
					theme_id: "Default Dark Modern".to_string(),
				},
			),
			(
				Wire::IPC::Keybinding::Add::Const,
				vec![
					json!("land.test"),
					json!("ctrl+k"),
					json!("editorTextFocus"),
				],
				Command::Domain::KeybindingAdd {
					command_id: "land.test".to_string(),
					keybinding: "ctrl+k".to_string(),
					when: Some("editorTextFocus".to_string()),
				},
			),
			(
				Wire::IPC::Keybinding::Remove::Const,
				vec![json!("land.test")],
				Command::Domain::KeybindingRemove {
					command_id: "land.test".to_string(),
				},
			),
			(
				Wire::IPC::Keybinding::Lookup::Const,
				vec![json!("land.test")],
				Command::Domain::KeybindingLookup {
					command_id: "land.test".to_string(),
				},
			),
			(
				Wire::IPC::Keybinding::Get_All::Const,
				Vec::new(),
				Command::Domain::KeybindingGetAll,
			),
			(
				Wire::IPC::Keybinding::Resolve::Const,
				vec![json!("ctrl+k"), json!({ "editorTextFocus":true })],
				Command::Domain::KeybindingResolve {
					key_expression: "ctrl+k".to_string(),
					context: json!({ "editorTextFocus":true }),
				},
			),
			(
				Wire::IPC::Keybinding::Evaluate_When::Const,
				vec![
					json!("editorTextFocus"),
					json!({ "editorTextFocus":true }),
				],
				Command::Domain::KeybindingEvaluateWhen {
					clause: Some("editorTextFocus".to_string()),
					context: Some(json!({ "editorTextFocus":true })),
				},
			),
			(
				Wire::IPC::Local_PTY::Attach_To_Process::Const,
				vec![json!({ "id":7 })],
				Command::Domain::LocalPTYAttachToProcess {
					arguments: vec![json!({ "id":7 })],
				},
			),
			(
				Wire::IPC::Local_PTY::Detach_From_Process::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYDetachFromProcess {
					arguments: vec![json!(7)],
				},
			),
			(
				Wire::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const,
				vec![json!("workspace"), json!(7)],
				Command::Domain::LocalPTYGetRevivedPTYNewID { old_id: 7 },
			),
			(
				Wire::IPC::Local_PTY::Install_Auto_Reply::Const,
				vec![json!({
					"match":"Password:",
					"answer":"secret",
					"useCustomAnswer":true,
				})],
				Command::Domain::LocalPTYInstallAutoReply {
					arguments: vec![json!({
						"match":"Password:",
						"answer":"secret",
						"useCustomAnswer":true,
					})],
				},
			),
			(
				Wire::IPC::Local_PTY::Refresh_Property::Const,
				vec![json!(7), json!(1)],
				Command::Domain::LocalPTYRefreshProperty {
					terminal_id: 7,
					property_id: 1,
				},
			),
			(
				Wire::IPC::Local_PTY::Uninstall_All_Auto_Replies::Const,
				Vec::new(),
				Command::Domain::LocalPTYUninstallAllAutoReplies,
			),
			(
				Wire::IPC::Decorations::Clear::Const,
				vec![json!("file:///tmp/land/a.rs")],
				Command::Domain::DecorationsClear {
					uri: "file:///tmp/land/a.rs".to_string(),
				},
			),
			(
				Wire::IPC::Decorations::Get_Many::Const,
				vec![json!([
					"file:///tmp/land/a.rs",
					7,
					"file:///tmp/land/b.rs"
				])],
				Command::Domain::DecorationsGetMany {
					uris: vec![
						"file:///tmp/land/a.rs".to_string(),
						"file:///tmp/land/b.rs".to_string(),
					],
				},
			),
			(
				Wire::IPC::Decorations::Set::Const,
				vec![json!("file:///tmp/land/a.rs"), json!({ "badge":"x" })],
				Command::Domain::DecorationsSet {
					uri: "file:///tmp/land/a.rs".to_string(),
					decoration: json!({ "badge":"x" }),
				},
			),
			(
				Wire::IPC::Git::Cancel::Const,
				vec![json!("op-1")],
				Command::Domain::GitCancel { arguments: vec![json!("op-1")] },
			),
			(
				Wire::IPC::Git::Checkout::Const,
				vec![json!("op-1"), json!("/repo"), json!("main"), json!(true)],
				Command::Domain::GitCheckout {
					arguments: vec![
						json!("op-1"),
						json!("/repo"),
						json!("main"),
						json!(true),
					],
				},
			),
			(
				Wire::IPC::Git::Clone::Const,
				vec![
					json!("op-1"),
					json!("https://example.invalid/repo.git"),
					json!("/tmp/repo"),
					json!("main"),
				],
				Command::Domain::GitClone {
					arguments: vec![
						json!("op-1"),
						json!("https://example.invalid/repo.git"),
						json!("/tmp/repo"),
						json!("main"),
					],
				},
			),
			(
				Wire::IPC::Git::Exec::Const,
				vec![json!({
					"Arguments":["status"],
					"cwd":"/repo",
					"operationId":"op-1",
				})],
				Command::Domain::GitExec {
					arguments: vec![json!({
						"Arguments":["status"],
						"cwd":"/repo",
						"operationId":"op-1",
					})],
				},
			),
			(
				Wire::IPC::Git::Fetch::Const,
				vec![json!("op-1"), json!("/repo")],
				Command::Domain::GitFetch {
					arguments: vec![json!("op-1"), json!("/repo")],
				},
			),
			(
				Wire::IPC::Git::Is_Available::Const,
				Vec::new(),
				Command::Domain::GitIsAvailable { arguments: Vec::new() },
			),
			(
				Wire::IPC::Git::Pull::Const,
				vec![json!("op-1"), json!("/repo")],
				Command::Domain::GitPull {
					arguments: vec![json!("op-1"), json!("/repo")],
				},
			),
			(
				Wire::IPC::Git::Push::Const,
				vec![
					json!("op-1"),
					json!("/repo"),
					json!(["--force-with-lease"]),
				],
				Command::Domain::GitPush {
					arguments: vec![
						json!("op-1"),
						json!("/repo"),
						json!(["--force-with-lease"]),
					],
				},
			),
			(
				Wire::IPC::Git::Rev_List_Count::Const,
				vec![json!("/repo"), json!("main"), json!("HEAD")],
				Command::Domain::GitRevListCount {
					arguments: vec![
						json!("/repo"),
						json!("main"),
						json!("HEAD"),
					],
				},
			),
			(
				Wire::IPC::Git::Rev_Parse::Const,
				vec![json!("/repo"), json!("HEAD")],
				Command::Domain::GitRevParse {
					arguments: vec![json!("/repo"), json!("HEAD")],
				},
			),
			(
				Wire::IPC::Debug::As_Debug_Source_URI::Const,
				vec![json!({ "path":"/tmp/land/a.rs" })],
				Command::Domain::DebugAsDebugSourceURI {
					source: json!({ "path":"/tmp/land/a.rs" }),
					session_id: String::new(),
				},
			),
			(
				Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const,
				Vec::new(),
				Command::Domain::LocalPTYAcceptDetachInstanceReply,
			),
			(
				Wire::IPC::Local_PTY::Clear_Buffer::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYClearBuffer { terminal_id: 7 },
			),
			(
				Wire::IPC::Local_PTY::Get_CWD::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYGetCWD { terminal_id: 7 },
			),
			(
				Wire::IPC::Local_PTY::Get_Initial_CWD::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYGetInitialCWD { terminal_id: 7 },
			),
			(
				Wire::IPC::Local_PTY::Get_WSL_Path::Const,
				Vec::new(),
				Command::Domain::LocalPTYGetWslPath,
			),
			(
				Wire::IPC::Local_PTY::Request_Detach_Instance::Const,
				Vec::new(),
				Command::Domain::LocalPTYRequestDetachInstance,
			),
			(
				Wire::IPC::Local_PTY::Send_Signal::Const,
				vec![json!(7), json!("SIGINT")],
				Command::Domain::LocalPTYSendSignal {
					terminal_id: 7,
					signal: "SIGINT".to_string(),
				},
			),
			(
				Wire::IPC::Local_PTY::Set_Next_Command_ID::Const,
				Vec::new(),
				Command::Domain::LocalPTYSetNextCommandID,
			),
			(
				Wire::IPC::Local_PTY::Set_Parent_Window::Const,
				Vec::new(),
				Command::Domain::LocalPTYSetParentWindow,
			),
			(
				Wire::IPC::Local_PTY::Set_Unicode_Version::Const,
				Vec::new(),
				Command::Domain::LocalPTYSetUnicodeVersion,
			),
			(
				Wire::IPC::Local_PTY::Shutdown_All::Const,
				Vec::new(),
				Command::Domain::LocalPTYShutdownAll,
			),
			(
				Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const,
				vec![json!(70000)],
				Command::Domain::LocalPTYFreePortKillProcess { port: 70000 },
			),
			(
				Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const,
				vec![json!([{ "id":7 }]), json!("en-US")],
				Command::Domain::LocalPTYReviveTerminalProcesses {
					arguments: vec![json!([{ "id":7 }]), json!("en-US")],
				},
			),
			(
				Wire::IPC::Local_PTY::Set_Active::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYSetActive { terminal_id: Some(7) },
			),
			(
				Wire::IPC::Local_PTY::Set_CWD::Const,
				vec![json!(7), json!("/tmp/land")],
				Command::Domain::LocalPTYSetCWD {
					terminal_id: 7,
					cwd: "/tmp/land".to_string(),
				},
			),
			(
				Wire::IPC::Local_PTY::Set_Interacted::Const,
				vec![json!({ "id":7, "interactedWith":true })],
				Command::Domain::LocalPTYSetInteracted {
					payload: json!({ "id":7, "interactedWith":true }),
				},
			),
			(
				Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYSetShellIntegrationActive {
					terminal_id: 7,
				},
			),
			(
				Wire::IPC::Local_PTY::Shell_Execution_End::Const,
				vec![json!({ "exitCode":0, "id":7 })],
				Command::Domain::LocalPTYShellExecutionEnd {
					payload: json!({ "exitCode":0, "id":7 }),
				},
			),
			(
				Wire::IPC::Local_PTY::Shell_Execution_Start::Const,
				vec![json!({ "commandLine":"ls", "id":7 })],
				Command::Domain::LocalPTYShellExecutionStart {
					payload: json!({ "commandLine":"ls", "id":7 }),
				},
			),
			(
				Wire::IPC::Local_PTY::Start::Const,
				vec![json!(7)],
				Command::Domain::LocalPTYStart { terminal_id: 7 },
			),
			(
				Wire::IPC::Local_PTY::Update_Property::Const,
				vec![json!(7), json!(2), json!("build")],
				Command::Domain::LocalPTYUpdateProperty {
					terminal_id: 7,
					property_id: 2,
					value: "build".to_string(),
				},
			),
			(
				Wire::IPC::Workspaces::Add_Recently_Opened::Const,
				vec![json!([{
					"folderUri":"file:///tmp/land",
					"label":"land",
				}])],
				Command::Domain::WorkspacesAddRecentlyOpened {
					entries: vec![json!({
						"folderUri":"file:///tmp/land",
						"label":"land",
					})],
				},
			),
			(
				Wire::IPC::Workspaces::Clear_Recently_Opened::Const,
				Vec::new(),
				Command::Domain::WorkspacesClearRecentlyOpened,
			),
			(
				Wire::IPC::Workspaces::Create_Untitled_Workspace::Const,
				Vec::new(),
				Command::Domain::WorkspacesCreateUntitledWorkspace,
			),
			(
				Wire::IPC::Workspaces::Delete_Untitled_Workspace::Const,
				vec![json!({ "configPath":"/tmp/Untitled.code-workspace" })],
				Command::Domain::WorkspacesDeleteUntitledWorkspace {
					target: json!({ "configPath":"/tmp/Untitled.code-workspace" }),
				},
			),
			(
				Wire::IPC::Workspaces::Enter_Workspace::Const,
				vec![json!("file:///tmp/land.code-workspace")],
				Command::Domain::WorkspacesEnterWorkspace {
					target: json!("file:///tmp/land.code-workspace"),
				},
			),
			(
				Wire::IPC::Workspaces::Remove_Recently_Opened::Const,
				vec![json!("file:///tmp/land")],
				Command::Domain::WorkspacesRemoveRecentlyOpened {
					uri: "file:///tmp/land".to_string(),
				},
			),
		];

		let Current = CommandPlan::Current::Fn::<Slice::Domain>();

		assert_eq!(All::Fn().len(), 158);

		for (WireName, Arguments, Expected) in Cases {
			let Decoded = DecodeOk(WireName, &Arguments);

			assert_eq!(
				Decoded, Expected,
				"{WireName} decodes to its typed command"
			);

			assert_eq!(Decoded.wire(), WireName);

			let Descriptor =
				Find::Fn(WireName).expect("remaining wire has a descriptor");

			assert_eq!(Descriptor.wire, WireName);

			assert_eq!(Decoded.descriptor().wire, WireName);

			assert_eq!(
				Current.resolve(Descriptor.capability),
				Some(Route::Native),
				"{WireName} capability is native"
			);
		}

		// --- handler-exact errors and defaults ---
		for WireName in [Wire::IPC::Commands::Execute::Const, Wire::IPC::Commands::Execute_Command::Const]
		{
			for Arguments in [
				Vec::new(),
				vec![json!(7)],
				vec![json!(null)],
				vec![json!({ "command":"x" })],
			] {
				assert_eq!(
					Decode::Remaining::Decode(WireName, &Arguments),

					Err(
						"commands:execute requires string command_id as first argument"
							.to_string()
					)
				);
			}

			// Extra post-id arguments survive verbatim in order.
			assert_eq!(
				DecodeOk(WireName, &[json!("cmd"), json!(1), json!("two")]),
				if WireName == Wire::IPC::Commands::Execute::Const {
					Command::Domain::CommandsExecute {
						command_id: "cmd".to_string(),
						arguments: vec![json!(1), json!("two")],
					}
				} else {
					Command::Domain::CommandsExecuteCommand {
						command_id: "cmd".to_string(),
						arguments: vec![json!(1), json!("two")],
					}
				}
			);
		}

		for Arguments in [Vec::new(), vec![json!(7)], vec![json!(null)]] {
			assert_eq!(
				Decode::Remaining::Decode(Wire::IPC::Themes::Set::Const, &Arguments),
				Err("themes:set requires themeID as first argument".to_string())
			);
		}

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Keybinding::Add::Const, &[]),
			Err("keybinding:add requires commandID".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Keybinding::Add::Const, &[json!("cmd")]),
			Err("keybinding:add requires keybinding".to_string())
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Keybinding::Add::Const,
				&[json!("cmd"), json!("ctrl+k"), json!(7)]
			),
			Command::Domain::KeybindingAdd {
				command_id: "cmd".to_string(),
				keybinding: "ctrl+k".to_string(),
				when: None,
			}
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Keybinding::Remove::Const, &[]),
			Err("keybinding:remove requires commandID".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Keybinding::Lookup::Const, &[json!(7)]),
			Err("keybinding:lookup requires commandID".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Keybinding::Resolve::Const, &[]),
			Err("keybinding:resolve requires a key expression".to_string())
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Keybinding::Resolve::Const,
				&[json!("ctrl+k"), json!("not-an-object")]
			),
			Command::Domain::KeybindingResolve {
				key_expression: "ctrl+k".to_string(),
				context: json!({}),
			}
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Keybinding::Evaluate_When::Const, &[]),
			Command::Domain::KeybindingEvaluateWhen {
				clause: None,
				context: None
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Keybinding::Evaluate_When::Const,
				&[json!(7), json!("not-an-object")]
			),
			Command::Domain::KeybindingEvaluateWhen {
				clause: None,
				context: None
			}
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Local_PTY::Refresh_Property::Const, &[]),
			Command::Domain::LocalPTYRefreshProperty {
				terminal_id: 0,
				property_id: 0,
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Local_PTY::Refresh_Property::Const,
				&[json!("7"), json!(-1)]
			),
			Command::Domain::LocalPTYRefreshProperty {
				terminal_id: 0,
				property_id: 0,
			}
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const, &[]),
			Command::Domain::LocalPTYGetRevivedPTYNewID { old_id: 0 }
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const,
				&[json!("workspace"), json!("7")]
			),
			Command::Domain::LocalPTYGetRevivedPTYNewID { old_id: 0 }
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Decorations::Clear::Const, &[]),
			Err("decorations:clear requires uri".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Decorations::Set::Const, &[]),
			Err("decorations:set requires uri".to_string())
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Decorations::Set::Const, &[json!("file:///tmp/a")]),
			Command::Domain::DecorationsSet {
				uri: "file:///tmp/a".to_string(),
				decoration: Value::Null,
			}
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Decorations::Get_Many::Const, &[]),
			Command::Domain::DecorationsGetMany { uris: Vec::new() }
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Decorations::Get_Many::Const, &[json!("not-an-array")]),
			Command::Domain::DecorationsGetMany { uris: Vec::new() }
		);

		// The Git rows carry every positional argument verbatim; the handler
		// owns shape validation and its own error strings.
		assert_eq!(
			DecodeOk(Wire::IPC::Git::Exec::Const, &[json!(7), json!("two")]),
			Command::Domain::GitExec {
				arguments: vec![json!(7), json!("two")]
			}
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Git::Is_Available::Const, &[]),
			Command::Domain::GitIsAvailable { arguments: Vec::new() }
		);

		// The literal localPty atoms default their id and signal exactly like
		// `ID_From_Args` / `Send_Signal`, and the debug source row normalizes
		// its payload exactly like the `asDebugSourceUri` route arm.
		for WireName in [
			Wire::IPC::Local_PTY::Get_CWD::Const,
			Wire::IPC::Local_PTY::Get_Initial_CWD::Const,
			Wire::IPC::Local_PTY::Clear_Buffer::Const,
		] {
			for Arguments in [
				Vec::new(),
				vec![json!("7")],
				vec![json!(-1)],
				vec![json!(1.5)],
				vec![json!(null)],
			] {
				let Expected = match WireName {
					Wire::IPC::Local_PTY::Get_CWD::Const => {
						Command::Domain::LocalPTYGetCWD { terminal_id: 0 }
					},

					Wire::IPC::Local_PTY::Get_Initial_CWD::Const => {
						Command::Domain::LocalPTYGetInitialCWD {
							terminal_id: 0,
						}
					},

					_ => {
						Command::Domain::LocalPTYClearBuffer { terminal_id: 0 }
					},
				};

				assert_eq!(DecodeOk(WireName, &Arguments), Expected);
			}
		}

		assert_eq!(
			DecodeOk(Wire::IPC::Local_PTY::Get_CWD::Const, &[json!(7), json!("ignored")]),
			Command::Domain::LocalPTYGetCWD { terminal_id: 7 }
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[]),
			Command::Domain::LocalPTYSendSignal {
				terminal_id: 0,
				signal: String::new(),
			}
		);

		assert_eq!(
			DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), json!(2)]),
			Command::Domain::LocalPTYSendSignal {
				terminal_id: 7,
				signal: "2".to_string(),
			}
		);

		for Signal in
			[json!(-2), json!(1.5), json!(null), json!(true), json!([])]
		{
			assert_eq!(
				DecodeOk(Wire::IPC::Local_PTY::Send_Signal::Const, &[json!(7), Signal]),
				Command::Domain::LocalPTYSendSignal {
					terminal_id: 7,
					signal: String::new(),
				}
			);
		}

		assert_eq!(
			DecodeOk(
				Wire::IPC::Local_PTY::Send_Signal::Const,
				&[json!("7"), json!("SIGTERM")]
			),
			Command::Domain::LocalPTYSendSignal {
				terminal_id: 0,
				signal: "SIGTERM".to_string(),
			}
		);

		for (WireName, Expected) in [
			(
				Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const,
				Command::Domain::LocalPTYAcceptDetachInstanceReply,
			),
			(Wire::IPC::Local_PTY::Get_WSL_Path::Const, Command::Domain::LocalPTYGetWslPath),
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
			(
				Wire::IPC::Local_PTY::Shutdown_All::Const,
				Command::Domain::LocalPTYShutdownAll,
			),
		] {
			assert_eq!(DecodeOk(WireName, &[]), Expected);

			assert_eq!(
				DecodeOk(WireName, &[json!("ignored"), json!(7)]),
				Expected
			);
		}

		assert_eq!(
			DecodeOk(Wire::IPC::Debug::As_Debug_Source_URI::Const, &[]),
			Command::Domain::DebugAsDebugSourceURI {
				source: Value::Null,
				session_id: String::new(),
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Debug::As_Debug_Source_URI::Const,
				&[json!({
					"source":{ "path":"/tmp/a.rs" },
					"sessionId":"s1",
				})]
			),
			Command::Domain::DebugAsDebugSourceURI {
				source: json!({ "path":"/tmp/a.rs" }),
				session_id: "s1".to_string(),
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Debug::As_Debug_Source_URI::Const,
				&[json!({ "source":"not-an-object", "session":"s2" })]
			),
			Command::Domain::DebugAsDebugSourceURI {
				source: json!({ "source":"not-an-object", "session":"s2" }),
				session_id: "s2".to_string(),
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::IPC::Debug::As_Debug_Source_URI::Const,
				&[json!({ "sourceReference":5 }), json!("s3")]
			),
			Command::Domain::DebugAsDebugSourceURI {
				source: json!({ "sourceReference":5 }),
				session_id: "s3".to_string(),
			}
		);

		// Wave-9 localPty relay rows default their handler-lenient slots
		// exactly like the terminal router's coercers.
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

		for (Arguments, Expected) in [
			(Vec::new(), None),
			(vec![json!(null)], None),
			(vec![json!("7")], None),
			(vec![json!(1.5)], None),
			(vec![json!(-1)], Some(-1)),
			(vec![json!(0)], Some(0)),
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
				DecodeOk(
					Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const,
					&Arguments
				),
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

		for WireName in [
			Wire::IPC::Local_PTY::Set_Interacted::Const,
			Wire::IPC::Local_PTY::Shell_Execution_Start::Const,
			Wire::IPC::Local_PTY::Shell_Execution_End::Const,
		] {
			for (Arguments, Expected) in [
				(Vec::new(), Value::Null),
				(vec![json!(null)], Value::Null),
				(vec![json!(7)], json!(7)),
				(vec![json!({ "id":7 }), json!("ignored")], json!({ "id":7 })),
			] {
				assert_eq!(
					DecodeOk(WireName, &Arguments),
					(match WireName {
						Wire::IPC::Local_PTY::Set_Interacted::Const => {
							Command::Domain::LocalPTYSetInteracted {
								payload: Expected,
							}
						},

						Wire::IPC::Local_PTY::Shell_Execution_Start::Const => {
							Command::Domain::LocalPTYShellExecutionStart {
								payload: Expected,
							}
						},

						_ => {
							Command::Domain::LocalPTYShellExecutionEnd {
								payload: Expected,
							}
						},
					})
				);
			}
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

		for Arguments in [
			Vec::new(),
			vec![json!([{ "id":7 }])],
			vec![json!("not-an-array"), json!("en-US")],
		] {
			assert_eq!(
				DecodeOk(Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const, &Arguments),
				Command::Domain::LocalPTYReviveTerminalProcesses {
					arguments: Arguments.clone(),
				}
			);
		}

		// Wave-9 workspace rows carry the router's own lenient first argument,
		// array, string or no argument at all.
		for (Arguments, Expected) in [
			(Vec::new(), Value::Null),
			(vec![json!(null)], Value::Null),
			(
				vec![json!("file:///tmp/land"), json!("ignored")],
				json!("file:///tmp/land"),
			),
			(
				vec![json!({ "path":"/tmp/land" })],
				json!({ "path":"/tmp/land" }),
			),
		] {
			assert_eq!(
				DecodeOk(Wire::IPC::Workspaces::Enter_Workspace::Const, &Arguments),
				Command::Domain::WorkspacesEnterWorkspace {
					target: Expected.clone()
				}
			);

			assert_eq!(
				DecodeOk(
					Wire::IPC::Workspaces::Delete_Untitled_Workspace::Const,
					&Arguments
				),
				Command::Domain::WorkspacesDeleteUntitledWorkspace {
					target: Expected,
				}
			);
		}

		for (Arguments, Expected) in [
			(Vec::new(), Vec::new()),
			(vec![json!(null)], Vec::new()),
			(vec![json!("not-an-array")], Vec::new()),
			(vec![json!([])], Vec::new()),
			(
				vec![json!([{ "folderUri":"file:///tmp/a" }, 7])],
				vec![json!({ "folderUri":"file:///tmp/a" }), json!(7)],
			),
		] {
			assert_eq!(
				DecodeOk(Wire::IPC::Workspaces::Add_Recently_Opened::Const, &Arguments),
				Command::Domain::WorkspacesAddRecentlyOpened {
					entries: Expected
				}
			);
		}

		for (Arguments, Expected) in [
			(Vec::new(), String::new()),
			(vec![json!(null)], String::new()),
			(vec![json!(7)], String::new()),
			(vec![json!("")], String::new()),
			(
				vec![json!("file:///tmp/a"), json!("ignored")],
				"file:///tmp/a".to_string(),
			),
		] {
			assert_eq!(
				DecodeOk(Wire::IPC::Workspaces::Remove_Recently_Opened::Const, &Arguments),
				Command::Domain::WorkspacesRemoveRecentlyOpened {
					uri: Expected
				}
			);
		}

		for WireName in [
			Wire::IPC::Workspaces::Clear_Recently_Opened::Const,
			Wire::IPC::Workspaces::Create_Untitled_Workspace::Const,
		] {
			let Expected = match WireName {
				Wire::IPC::Workspaces::Clear_Recently_Opened::Const => {
					Command::Domain::WorkspacesClearRecentlyOpened
				},

				_ => Command::Domain::WorkspacesCreateUntitledWorkspace,
			};

			assert_eq!(DecodeOk(WireName, &[]), Expected);

			assert_eq!(
				DecodeOk(WireName, &[json!("ignored"), json!(7)]),
				Expected
			);
		}

		// Wires outside this slice are left to the original decoder.
		assert_eq!(
			Decode::Remaining::Decode(Wire::IPC::Commands::Get_All::Const, &[]),
			Ok(None)
		);

		assert_eq!(Decode::Remaining::Decode("bogus:wire", &[]), Ok(None));

		// --- capability plan covers every new row ---
		for (CapabilityID, WireName) in [
			("commands.execute", Wire::IPC::Commands::Execute::Const),
			("commands.executeCommand", Wire::IPC::Commands::Execute_Command::Const),
			("debug.asDebugSourceUri", Wire::IPC::Debug::As_Debug_Source_URI::Const),
			("decorations.clear", Wire::IPC::Decorations::Clear::Const),
			("decorations.getMany", Wire::IPC::Decorations::Get_Many::Const),
			("decorations.set", Wire::IPC::Decorations::Set::Const),
			("git.cancel", Wire::IPC::Git::Cancel::Const),
			("git.checkout", Wire::IPC::Git::Checkout::Const),
			("git.clone", Wire::IPC::Git::Clone::Const),
			("git.exec", Wire::IPC::Git::Exec::Const),
			("git.fetch", Wire::IPC::Git::Fetch::Const),
			("git.isAvailable", Wire::IPC::Git::Is_Available::Const),
			("git.pull", Wire::IPC::Git::Pull::Const),
			("git.push", Wire::IPC::Git::Push::Const),
			("git.revListCount", Wire::IPC::Git::Rev_List_Count::Const),
			("git.revParse", Wire::IPC::Git::Rev_Parse::Const),
			("keybinding.add", Wire::IPC::Keybinding::Add::Const),
			("keybinding.evaluateWhen", Wire::IPC::Keybinding::Evaluate_When::Const),
			("keybinding.getAll", Wire::IPC::Keybinding::Get_All::Const),
			("keybinding.lookup", Wire::IPC::Keybinding::Lookup::Const),
			("keybinding.remove", Wire::IPC::Keybinding::Remove::Const),
			("keybinding.resolve", Wire::IPC::Keybinding::Resolve::Const),
			(
				"localPty.acceptDetachInstanceReply",
				Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const,
			),
			("localPty.attachToProcess", Wire::IPC::Local_PTY::Attach_To_Process::Const),
			("localPty.clearBuffer", Wire::IPC::Local_PTY::Clear_Buffer::Const),
			("localPty.detachFromProcess", Wire::IPC::Local_PTY::Detach_From_Process::Const),
			("localPty.getCwd", Wire::IPC::Local_PTY::Get_CWD::Const),
			("localPty.getInitialCwd", Wire::IPC::Local_PTY::Get_Initial_CWD::Const),
			(
				"localPty.getRevivedPtyNewId",
				Wire::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const,
			),
			("localPty.getWslPath", Wire::IPC::Local_PTY::Get_WSL_Path::Const),
			("localPty.installAutoReply", Wire::IPC::Local_PTY::Install_Auto_Reply::Const),
			("localPty.refreshProperty", Wire::IPC::Local_PTY::Refresh_Property::Const),
			(
				"localPty.requestDetachInstance",
				Wire::IPC::Local_PTY::Request_Detach_Instance::Const,
			),
			("localPty.sendSignal", Wire::IPC::Local_PTY::Send_Signal::Const),
			("localPty.setNextCommandId", Wire::IPC::Local_PTY::Set_Next_Command_ID::Const),
			("localPty.setParentWindow", Wire::IPC::Local_PTY::Set_Parent_Window::Const),
			("localPty.setUnicodeVersion", Wire::IPC::Local_PTY::Set_Unicode_Version::Const),
			("localPty.shutdownAll", Wire::IPC::Local_PTY::Shutdown_All::Const),
			(
				"localPty.uninstallAllAutoReplies",
				Wire::IPC::Local_PTY::Uninstall_All_Auto_Replies::Const,
			),
			("themes.set", Wire::IPC::Themes::Set::Const),
			(
				"localPty.freePortKillProcess",
				Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const,
			),
			(
				"localPty.reviveTerminalProcesses",
				Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const,
			),
			("localPty.setActive", Wire::IPC::Local_PTY::Set_Active::Const),
			("localPty.setCwd", Wire::IPC::Local_PTY::Set_CWD::Const),
			("localPty.setInteracted", Wire::IPC::Local_PTY::Set_Interacted::Const),
			(
				"localPty.setShellIntegrationActive",
				Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const,
			),
			("localPty.shellExecutionEnd", Wire::IPC::Local_PTY::Shell_Execution_End::Const),
			(
				"localPty.shellExecutionStart",
				Wire::IPC::Local_PTY::Shell_Execution_Start::Const,
			),
			("localPty.start", Wire::IPC::Local_PTY::Start::Const),
			("localPty.updateProperty", Wire::IPC::Local_PTY::Update_Property::Const),
			(
				"workspaces.addRecentlyOpened",
				Wire::IPC::Workspaces::Add_Recently_Opened::Const,
			),
			(
				"workspaces.clearRecentlyOpened",
				Wire::IPC::Workspaces::Clear_Recently_Opened::Const,
			),
			(
				"workspaces.createUntitledWorkspace",
				Wire::IPC::Workspaces::Create_Untitled_Workspace::Const,
			),
			(
				"workspaces.deleteUntitledWorkspace",
				Wire::IPC::Workspaces::Delete_Untitled_Workspace::Const,
			),
			("workspaces.enterWorkspace", Wire::IPC::Workspaces::Enter_Workspace::Const),
			(
				"workspaces.removeRecentlyOpened",
				Wire::IPC::Workspaces::Remove_Recently_Opened::Const,
			),
		] {
			let Descriptor = Find::Fn(WireName).expect("descriptor");

			assert_eq!(Descriptor.capability, Capability::new(CapabilityID));

			assert_eq!(
				Current.resolve(Descriptor.capability),
				Some(Route::Native)
			);

			assert_eq!(
				Descriptor.fallback,
				Reactor::Capability::Fallback::Legacy
			);
		}

		// --- detached dispatch falls through and direct execute names the wire
		// ---
		let Detached = ExecutionContext::Struct::Detached();

		let FullPlan = CommandPlan::Current::Fn::<Slice::Domain>();

		for (WireName, Arguments) in [
			(
				Wire::IPC::Commands::Execute::Const,
				vec![json!("workbench.action.reloadWindow")],
			),
			(
				Wire::IPC::Commands::Execute_Command::Const,
				vec![json!("workbench.action.reloadWindow")],
			),
			(Wire::IPC::Themes::Set::Const, vec![json!("Default Dark Modern")]),
			(Wire::IPC::Keybinding::Add::Const, vec![json!("land.test"), json!("ctrl+k")]),
			(Wire::IPC::Keybinding::Remove::Const, vec![json!("land.test")]),
			(Wire::IPC::Keybinding::Lookup::Const, vec![json!("land.test")]),
			(Wire::IPC::Keybinding::Get_All::Const, Vec::new()),
			(Wire::IPC::Keybinding::Resolve::Const, vec![json!("ctrl+k")]),
			(Wire::IPC::Keybinding::Evaluate_When::Const, vec![json!("editorTextFocus")]),
			(Wire::IPC::Local_PTY::Attach_To_Process::Const, vec![json!(1)]),
			(Wire::IPC::Local_PTY::Detach_From_Process::Const, vec![json!(1)]),
			(
				Wire::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const,
				vec![json!("workspace"), json!(1)],
			),
			(
				Wire::IPC::Local_PTY::Install_Auto_Reply::Const,
				vec![json!({ "match":"x", "answer":"y" })],
			),
			(Wire::IPC::Local_PTY::Refresh_Property::Const, vec![json!(1), json!(0)]),
			(Wire::IPC::Local_PTY::Uninstall_All_Auto_Replies::Const, Vec::new()),
			(Wire::IPC::Local_PTY::Get_CWD::Const, vec![json!(1)]),
			(Wire::IPC::Local_PTY::Get_Initial_CWD::Const, vec![json!(1)]),
			(Wire::IPC::Local_PTY::Send_Signal::Const, vec![json!(1), json!("SIGINT")]),
			(Wire::IPC::Local_PTY::Shutdown_All::Const, Vec::new()),
			(Wire::IPC::Decorations::Clear::Const, vec![json!("file:///tmp/land/a.rs")]),
			(
				Wire::IPC::Decorations::Get_Many::Const,
				vec![json!(["file:///tmp/land/a.rs"])],
			),
			(
				Wire::IPC::Decorations::Set::Const,
				vec![json!("file:///tmp/land/a.rs"), json!({ "badge":"x" })],
			),
			(Wire::IPC::Git::Cancel::Const, vec![json!("op-1")]),
			(
				Wire::IPC::Git::Checkout::Const,
				vec![json!("op-1"), json!("/repo"), json!("main"), json!(true)],
			),
			(
				Wire::IPC::Git::Clone::Const,
				vec![
					json!("op-1"),
					json!("https://example.invalid/repo.git"),
					json!("/tmp/repo"),
				],
			),
			(
				Wire::IPC::Git::Exec::Const,
				vec![json!({ "Arguments":["status"], "cwd":"/repo" })],
			),
			(Wire::IPC::Git::Fetch::Const, vec![json!("op-1"), json!("/repo")]),
			(Wire::IPC::Git::Is_Available::Const, Vec::new()),
			(Wire::IPC::Git::Pull::Const, vec![json!("op-1"), json!("/repo")]),
			(Wire::IPC::Git::Push::Const, vec![json!("op-1"), json!("/repo")]),
			(
				Wire::IPC::Git::Rev_List_Count::Const,
				vec![json!("/repo"), json!("main"), json!("HEAD")],
			),
			(Wire::IPC::Git::Rev_Parse::Const, vec![json!("/repo"), json!("HEAD")]),
			(Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const, vec![json!(70000)]),
			(
				Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const,
				vec![json!([{ "id":7 }])],
			),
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
			// Workspace lifecycle/recently-opened rows are exercised only with
			// a detached context here: `Runtime::Execute` answers the missing
			// runtime error before the router runs, so tests never write app
			// data or `RecentlyOpened.json` under the user's home directory.
			(
				Wire::IPC::Workspaces::Add_Recently_Opened::Const,
				vec![json!([{ "folderUri":"file:///tmp/land" }])],
			),
			(Wire::IPC::Workspaces::Clear_Recently_Opened::Const, Vec::new()),
			(Wire::IPC::Workspaces::Create_Untitled_Workspace::Const, Vec::new()),
			(
				Wire::IPC::Workspaces::Delete_Untitled_Workspace::Const,
				vec![json!({ "configPath":"/tmp/Untitled.code-workspace" })],
			),
			(
				Wire::IPC::Workspaces::Enter_Workspace::Const,
				vec![json!("file:///tmp/land.code-workspace")],
			),
			(
				Wire::IPC::Workspaces::Remove_Recently_Opened::Const,
				vec![json!("file:///tmp/land")],
			),
		] {
			assert_eq!(
				Dispatch::TryWithContext::Fn::<Slice::Domain>(
					WireName, &Arguments, FullPlan, &Detached
				)
				.await,
				None,
				"{WireName} must fall through while detached"
			);

			assert_eq!(
				Runtime::Execute::Fn(
					DecodeOk(WireName, &Arguments),
					Detached.clone()
				)
				.await,
				Err(format!(
					"{}: requires an application runtime context",
					WireName
				)),
				"{WireName} executed detached reports the missing runtime"
			);
		}

		// --- detached literal localPty atoms and debug:asDebugSourceUri run
		// without a runtime or handle ---
		for (WireName, Arguments, Expected) in [
			(
				Wire::IPC::Local_PTY::Accept_Detach_Instance_Reply::Const,
				Vec::new(),
				Value::Null,
			),
			(Wire::IPC::Local_PTY::Clear_Buffer::Const, vec![json!(7)], Value::Null),
			(Wire::IPC::Local_PTY::Get_WSL_Path::Const, Vec::new(), Value::Null),
			(Wire::IPC::Local_PTY::Request_Detach_Instance::Const, Vec::new(), Value::Null),
			(Wire::IPC::Local_PTY::Set_Next_Command_ID::Const, Vec::new(), Value::Null),
			(Wire::IPC::Local_PTY::Set_Parent_Window::Const, Vec::new(), Value::Null),
			(Wire::IPC::Local_PTY::Set_Unicode_Version::Const, Vec::new(), Value::Null),
			(
				Wire::IPC::Debug::As_Debug_Source_URI::Const,
				vec![json!({ "sessionId":"s1", "sourceReference":7 })],
				json!("debug:sourceReference?sourceReference=7&session=s1"),
			),
		] {
			assert_eq!(
				Dispatch::TryWithContext::Fn::<Slice::Domain>(
					WireName, &Arguments, FullPlan, &Detached
				)
				.await,
				Some(Ok(Expected.clone())),
				"{WireName} runs detached with its native acknowledgement"
			);

			assert_eq!(
				Runtime::Execute::Fn(
					DecodeOk(WireName, &Arguments),
					Detached.clone()
				)
				.await,
				Ok(Expected),
				"{WireName} executes detached without a runtime"
			);
		}
	});
}

use crate::IPC::CommandRuntime::Slice;