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
			Dispatch,
			ExecutionContext,
			Plan as CommandPlan,
			Decode,
			Runtime,
		};

		let DecodeOk = |WireName:&str, Arguments:&[Value]| {
			Decode::Remaining::Decode(WireName, Arguments)
				.expect("remaining decode ok")
				.expect("remaining wire decodes")
		};

		// --- typed decode for every new wire ---
	let Cases:[(&str, Vec<Value>, Command::Domain::Enum); 56] = [
			(
				Wire::Commands_Execute,

				vec![
					json!("workbench.action.openSettings"),

					json!("editor.fontSize"),

					json!({ "nested":true }),
				],

				Command::Domain::CommandsExecute {
					command_id:"workbench.action.openSettings".to_string(),
					arguments:vec![
						json!("editor.fontSize"),
						json!({ "nested":true }),
					],
				},
			),
			(
				Wire::Commands_Execute_Command,

				vec![json!("workbench.action.reloadWindow")],

				Command::Domain::CommandsExecuteCommand {
					command_id:"workbench.action.reloadWindow".to_string(),
					arguments:Vec::new(),
				},
			),
			(
				Wire::Themes_Set,

				vec![json!("Default Dark Modern")],

				Command::Domain::ThemesSet {
					theme_id:"Default Dark Modern".to_string(),
				},
			),
			(
				Wire::Keybinding_Add,

				vec![
					json!("land.test"),

					json!("ctrl+k"),

					json!("editorTextFocus"),
				],

				Command::Domain::KeybindingAdd {
					command_id:"land.test".to_string(),
					keybinding:"ctrl+k".to_string(),
					when:Some("editorTextFocus".to_string()),
				},
			),
			(
				Wire::Keybinding_Remove,

				vec![json!("land.test")],

				Command::Domain::KeybindingRemove {
					command_id:"land.test".to_string(),
				},
			),
			(
				Wire::Keybinding_Lookup,

				vec![json!("land.test")],

				Command::Domain::KeybindingLookup {
					command_id:"land.test".to_string(),
				},
			),
			(
				Wire::Keybinding_Get_All,

				Vec::new(),

				Command::Domain::KeybindingGetAll,
			),
			(
				Wire::Keybinding_Resolve,

				vec![json!("ctrl+k"), json!({ "editorTextFocus":true })],

				Command::Domain::KeybindingResolve {
					key_expression:"ctrl+k".to_string(),
					context:json!({ "editorTextFocus":true }),
				},
			),
			(
				Wire::Keybinding_Evaluate_When,

				vec![
					json!("editorTextFocus"),

					json!({ "editorTextFocus":true }),
				],

				Command::Domain::KeybindingEvaluateWhen {
					clause:Some("editorTextFocus".to_string()),
					context:Some(json!({ "editorTextFocus":true })),
				},
			),
			(
				Wire::Local_PTY_Attach_To_Process,

				vec![json!({ "id":7 })],

				Command::Domain::LocalPTYAttachToProcess {
					arguments:vec![json!({ "id":7 })],
				},
			),
			(
				Wire::Local_PTY_Detach_From_Process,

				vec![json!(7)],

				Command::Domain::LocalPTYDetachFromProcess {
					arguments:vec![json!(7)],
				},
			),
			(
				Wire::Local_PTY_Get_Revived_PTY_New_ID,

				vec![json!("workspace"), json!(7)],

				Command::Domain::LocalPTYGetRevivedPTYNewID { old_id:7 },
			),
			(
				Wire::Local_PTY_Install_Auto_Reply,

				vec![json!({
					"match":"Password:",
					"answer":"secret",
					"useCustomAnswer":true,
				})],

				Command::Domain::LocalPTYInstallAutoReply {
					arguments:vec![json!({
						"match":"Password:",
						"answer":"secret",
						"useCustomAnswer":true,
					})],
				},
			),
			(
				Wire::Local_PTY_Refresh_Property,

				vec![json!(7), json!(1)],

				Command::Domain::LocalPTYRefreshProperty {
					terminal_id:7,
					property_id:1,
				},
			),
			(
				Wire::Local_PTY_Uninstall_All_Auto_Replies,

				Vec::new(),

				Command::Domain::LocalPTYUninstallAllAutoReplies,
			),
			(
				Wire::Decorations_Clear,

				vec![json!("file:///tmp/land/a.rs")],

				Command::Domain::DecorationsClear {
					uri:"file:///tmp/land/a.rs".to_string(),
				},
			),
			(
				Wire::Decorations_Get_Many,

				vec![json!([
					"file:///tmp/land/a.rs",

					7,

					"file:///tmp/land/b.rs"
				])],

				Command::Domain::DecorationsGetMany {
					uris:vec![
						"file:///tmp/land/a.rs".to_string(),
						"file:///tmp/land/b.rs".to_string(),
					],
				},
			),
			(
				Wire::Decorations_Set,

				vec![json!("file:///tmp/land/a.rs"), json!({ "badge":"x" })],

				Command::Domain::DecorationsSet {
					uri:"file:///tmp/land/a.rs".to_string(),
					decoration:json!({ "badge":"x" }),
				},
			),
			(
				Wire::Git_Cancel,

				vec![json!("op-1")],

				Command::Domain::GitCancel { arguments:vec![json!("op-1")] },
			),
			(
				Wire::Git_Checkout,

				vec![json!("op-1"), json!("/repo"), json!("main"), json!(true)],

				Command::Domain::GitCheckout {
					arguments:vec![
						json!("op-1"),
						json!("/repo"),
						json!("main"),
						json!(true),
					],
				},
			),
			(
				Wire::Git_Clone,

				vec![
					json!("op-1"),

					json!("https://example.invalid/repo.git"),

					json!("/tmp/repo"),

					json!("main"),
				],

				Command::Domain::GitClone {
					arguments:vec![
						json!("op-1"),
						json!("https://example.invalid/repo.git"),
						json!("/tmp/repo"),
						json!("main"),
					],
				},
			),
			(
				Wire::Git_Exec,

				vec![json!({
					"Arguments":["status"],
					"cwd":"/repo",
					"operationId":"op-1",
				})],

				Command::Domain::GitExec {
					arguments:vec![json!({
						"Arguments":["status"],
						"cwd":"/repo",
						"operationId":"op-1",
					})],
				},
			),
			(
				Wire::Git_Fetch,

				vec![json!("op-1"), json!("/repo")],

				Command::Domain::GitFetch {
					arguments:vec![json!("op-1"), json!("/repo")],
				},
			),
			(
				Wire::Git_Is_Available,

				Vec::new(),

				Command::Domain::GitIsAvailable { arguments:Vec::new() },
			),
			(
				Wire::Git_Pull,

				vec![json!("op-1"), json!("/repo")],

				Command::Domain::GitPull {
					arguments:vec![json!("op-1"), json!("/repo")],
				},
			),
			(
				Wire::Git_Push,

				vec![
					json!("op-1"),

					json!("/repo"),

					json!(["--force-with-lease"]),
				],

				Command::Domain::GitPush {
					arguments:vec![
						json!("op-1"),
						json!("/repo"),
						json!(["--force-with-lease"]),
					],
				},
			),
			(
				Wire::Git_Rev_List_Count,

				vec![json!("/repo"), json!("main"), json!("HEAD")],

				Command::Domain::GitRevListCount {
					arguments:vec![
						json!("/repo"),
						json!("main"),
						json!("HEAD"),
					],
				},
			),
			(
				Wire::Git_Rev_Parse,

				vec![json!("/repo"), json!("HEAD")],

				Command::Domain::GitRevParse {
					arguments:vec![json!("/repo"), json!("HEAD")],
				},
			),
			(
				Wire::Debug_As_Debug_Source_URI,

				vec![json!({ "path":"/tmp/land/a.rs" })],

				Command::Domain::DebugAsDebugSourceURI {
					source:json!({ "path":"/tmp/land/a.rs" }),
					session_id:String::new(),
				},
			),
			(
				Wire::Local_PTY_Accept_Detach_Instance_Reply,

				Vec::new(),

				Command::Domain::LocalPTYAcceptDetachInstanceReply,
			),
			(
				Wire::Local_PTY_Clear_Buffer,

				vec![json!(7)],

				Command::Domain::LocalPTYClearBuffer { terminal_id:7 },
			),
			(
				Wire::Local_PTY_Get_CWD,

				vec![json!(7)],

				Command::Domain::LocalPTYGetCWD { terminal_id:7 },
			),
			(
				Wire::Local_PTY_Get_Initial_CWD,

				vec![json!(7)],

				Command::Domain::LocalPTYGetInitialCWD { terminal_id:7 },
			),
			(
				Wire::Local_PTY_Get_WSL_Path,

				Vec::new(),

				Command::Domain::LocalPTYGetWslPath,
			),
			(
				Wire::Local_PTY_Request_Detach_Instance,

				Vec::new(),

				Command::Domain::LocalPTYRequestDetachInstance,
			),
			(
				Wire::Local_PTY_Send_Signal,

				vec![json!(7), json!("SIGINT")],

				Command::Domain::LocalPTYSendSignal {
					terminal_id:7,
					signal:"SIGINT".to_string(),
				},
			),
			(
				Wire::Local_PTY_Set_Next_Command_ID,

				Vec::new(),

				Command::Domain::LocalPTYSetNextCommandID,
			),
			(
				Wire::Local_PTY_Set_Parent_Window,

				Vec::new(),

				Command::Domain::LocalPTYSetParentWindow,
			),
			(
				Wire::Local_PTY_Set_Unicode_Version,

				Vec::new(),

				Command::Domain::LocalPTYSetUnicodeVersion,
			),
			(
				Wire::Local_PTY_Shutdown_All,

				Vec::new(),

				Command::Domain::LocalPTYShutdownAll,
			),
			(
				Wire::Local_PTY_Free_Port_Kill_Process,

				vec![json!(70000)],

				Command::Domain::LocalPTYFreePortKillProcess { port:70000 },
			),
			(
				Wire::Local_PTY_Revive_Terminal_Processes,

				vec![json!([{ "id":7 }]), json!("en-US")],

				Command::Domain::LocalPTYReviveTerminalProcesses {
					arguments:vec![json!([{ "id":7 }]), json!("en-US")],
				},
			),
			(
				Wire::Local_PTY_Set_Active,

				vec![json!(7)],

				Command::Domain::LocalPTYSetActive { terminal_id:Some(7) },
			),
			(
				Wire::Local_PTY_Set_CWD,

				vec![json!(7), json!("/tmp/land")],

				Command::Domain::LocalPTYSetCWD {
					terminal_id:7,
					cwd:"/tmp/land".to_string(),
				},
			),
			(
				Wire::Local_PTY_Set_Interacted,

				vec![json!({ "id":7, "interactedWith":true })],

				Command::Domain::LocalPTYSetInteracted {
					payload:json!({ "id":7, "interactedWith":true }),
				},
			),
			(
				Wire::Local_PTY_Set_Shell_Integration_Active,

				vec![json!(7)],

				Command::Domain::LocalPTYSetShellIntegrationActive {
					terminal_id:7,
				},
			),
			(
				Wire::Local_PTY_Shell_Execution_End,

				vec![json!({ "exitCode":0, "id":7 })],

				Command::Domain::LocalPTYShellExecutionEnd {
					payload:json!({ "exitCode":0, "id":7 }),
				},
			),
			(
				Wire::Local_PTY_Shell_Execution_Start,

				vec![json!({ "commandLine":"ls", "id":7 })],

				Command::Domain::LocalPTYShellExecutionStart {
					payload:json!({ "commandLine":"ls", "id":7 }),
				},
			),
			(
				Wire::Local_PTY_Start,

				vec![json!(7)],

				Command::Domain::LocalPTYStart { terminal_id:7 },
			),
			(
				Wire::Local_PTY_Update_Property,

				vec![json!(7), json!(2), json!("build")],

				Command::Domain::LocalPTYUpdateProperty {
					terminal_id:7,
					property_id:2,
					value:"build".to_string(),
				},
			),
			(
				Wire::Workspaces_Add_Recently_Opened,

				vec![json!([{
					"folderUri":"file:///tmp/land",
					"label":"land",
				}])],

				Command::Domain::WorkspacesAddRecentlyOpened {
					entries:vec![json!({
						"folderUri":"file:///tmp/land",
						"label":"land",
					})],
				},
			),
			(
				Wire::Workspaces_Clear_Recently_Opened,

				Vec::new(),

				Command::Domain::WorkspacesClearRecentlyOpened,
			),
			(
				Wire::Workspaces_Create_Untitled_Workspace,

				Vec::new(),

				Command::Domain::WorkspacesCreateUntitledWorkspace,
			),
			(
				Wire::Workspaces_Delete_Untitled_Workspace,

				vec![json!({ "configPath":"/tmp/Untitled.code-workspace" })],

				Command::Domain::WorkspacesDeleteUntitledWorkspace {
					target:json!({ "configPath":"/tmp/Untitled.code-workspace" }),
				},
			),
			(
				Wire::Workspaces_Enter_Workspace,

				vec![json!("file:///tmp/land.code-workspace")],

				Command::Domain::WorkspacesEnterWorkspace {
					target:json!("file:///tmp/land.code-workspace"),
				},
			),
			(
				Wire::Workspaces_Remove_Recently_Opened,

				vec![json!("file:///tmp/land")],

				Command::Domain::WorkspacesRemoveRecentlyOpened {
					uri:"file:///tmp/land".to_string(),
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
		for WireName in [Wire::Commands_Execute, Wire::Commands_Execute_Command]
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

				if WireName == Wire::Commands_Execute {
					Command::Domain::CommandsExecute {
						command_id:"cmd".to_string(),
						arguments:vec![json!(1), json!("two")],
					}
				} else {
					Command::Domain::CommandsExecuteCommand {
						command_id:"cmd".to_string(),
						arguments:vec![json!(1), json!("two")],
					}
				}
			);
		}

		for Arguments in [Vec::new(), vec![json!(7)], vec![json!(null)]] {
			assert_eq!(
				Decode::Remaining::Decode(Wire::Themes_Set, &Arguments),

				Err("themes:set requires themeID as first argument".to_string())
			);
		}

		assert_eq!(
			Decode::Remaining::Decode(Wire::Keybinding_Add, &[]),

			Err("keybinding:add requires commandID".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::Keybinding_Add, &[json!("cmd")]),

			Err("keybinding:add requires keybinding".to_string())
		);

		assert_eq!(
			DecodeOk(
				Wire::Keybinding_Add,

				&[json!("cmd"), json!("ctrl+k"), json!(7)]
			),

			Command::Domain::KeybindingAdd {
				command_id:"cmd".to_string(),
				keybinding:"ctrl+k".to_string(),
				when:None,
			}
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::Keybinding_Remove, &[]),

			Err("keybinding:remove requires commandID".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::Keybinding_Lookup, &[json!(7)]),

			Err("keybinding:lookup requires commandID".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::Keybinding_Resolve, &[]),

			Err("keybinding:resolve requires a key expression".to_string())
		);

		assert_eq!(
			DecodeOk(
				Wire::Keybinding_Resolve,

				&[json!("ctrl+k"), json!("not-an-object")]
			),

			Command::Domain::KeybindingResolve {
				key_expression:"ctrl+k".to_string(),
				context:json!({}),
			}
		);

		assert_eq!(
			DecodeOk(Wire::Keybinding_Evaluate_When, &[]),

			Command::Domain::KeybindingEvaluateWhen { clause:None, context:None }
		);

		assert_eq!(
			DecodeOk(
				Wire::Keybinding_Evaluate_When,

				&[json!(7), json!("not-an-object")]
			),

			Command::Domain::KeybindingEvaluateWhen { clause:None, context:None }
		);

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Refresh_Property, &[]),

			Command::Domain::LocalPTYRefreshProperty {
				terminal_id:0,
				property_id:0,
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::Local_PTY_Refresh_Property,

				&[json!("7"), json!(-1)]
			),

			Command::Domain::LocalPTYRefreshProperty {
				terminal_id:0,
				property_id:0,
			}
		);

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Get_Revived_PTY_New_ID, &[]),

			Command::Domain::LocalPTYGetRevivedPTYNewID { old_id:0 }
		);

		assert_eq!(
			DecodeOk(
				Wire::Local_PTY_Get_Revived_PTY_New_ID,

				&[json!("workspace"), json!("7")]
			),

			Command::Domain::LocalPTYGetRevivedPTYNewID { old_id:0 }
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::Decorations_Clear, &[]),

			Err("decorations:clear requires uri".to_string())
		);

		assert_eq!(
			Decode::Remaining::Decode(Wire::Decorations_Set, &[]),

			Err("decorations:set requires uri".to_string())
		);

		assert_eq!(
			DecodeOk(Wire::Decorations_Set, &[json!("file:///tmp/a")]),

			Command::Domain::DecorationsSet {
				uri:"file:///tmp/a".to_string(),
				decoration:Value::Null,
			}
		);

		assert_eq!(
			DecodeOk(Wire::Decorations_Get_Many, &[]),

			Command::Domain::DecorationsGetMany { uris:Vec::new() }
		);

		assert_eq!(
			DecodeOk(Wire::Decorations_Get_Many, &[json!("not-an-array")]),

			Command::Domain::DecorationsGetMany { uris:Vec::new() }
		);

		// The Git rows carry every positional argument verbatim; the handler
		// owns shape validation and its own error strings.
		assert_eq!(
			DecodeOk(Wire::Git_Exec, &[json!(7), json!("two")]),

			Command::Domain::GitExec { arguments:vec![json!(7), json!("two")] }
		);

		assert_eq!(
			DecodeOk(Wire::Git_Is_Available, &[]),

			Command::Domain::GitIsAvailable { arguments:Vec::new() }
		);

		// The literal localPty atoms default their id and signal exactly like
		// `ID_From_Args` / `Send_Signal`, and the debug source row normalizes
		// its payload exactly like the `asDebugSourceUri` route arm.
		for WireName in [
			Wire::Local_PTY_Get_CWD,
			Wire::Local_PTY_Get_Initial_CWD,
			Wire::Local_PTY_Clear_Buffer,
		] {
			for Arguments in [
				Vec::new(),
				vec![json!("7")],
				vec![json!(-1)],
				vec![json!(1.5)],
				vec![json!(null)],
			] {
				let Expected = match WireName {
					Wire::Local_PTY_Get_CWD => {
						Command::Domain::LocalPTYGetCWD { terminal_id:0 }
					},

					Wire::Local_PTY_Get_Initial_CWD => {
						Command::Domain::LocalPTYGetInitialCWD { terminal_id:0 }
					},

					_ => Command::Domain::LocalPTYClearBuffer { terminal_id:0 },
				};

				assert_eq!(DecodeOk(WireName, &Arguments), Expected);
			}
		}

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Get_CWD, &[json!(7), json!("ignored")]),

			Command::Domain::LocalPTYGetCWD { terminal_id:7 }
		);

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Send_Signal, &[]),

			Command::Domain::LocalPTYSendSignal {
				terminal_id:0,
				signal:String::new(),
			}
		);

		assert_eq!(
			DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), json!(2)]),

			Command::Domain::LocalPTYSendSignal {
				terminal_id:7,
				signal:"2".to_string(),
			}
		);

		for Signal in
			[json!(-2), json!(1.5), json!(null), json!(true), json!([])]
		{
			assert_eq!(
				DecodeOk(Wire::Local_PTY_Send_Signal, &[json!(7), Signal]),

				Command::Domain::LocalPTYSendSignal {
					terminal_id:7,
					signal:String::new(),
				}
			);
		}

		assert_eq!(
			DecodeOk(
				Wire::Local_PTY_Send_Signal,

				&[json!("7"), json!("SIGTERM")]
			),

			Command::Domain::LocalPTYSendSignal {
				terminal_id:0,
				signal:"SIGTERM".to_string(),
			}
		);

		for (WireName, Expected) in [
			(
				Wire::Local_PTY_Accept_Detach_Instance_Reply,

				Command::Domain::LocalPTYAcceptDetachInstanceReply,
			),
			(Wire::Local_PTY_Get_WSL_Path, Command::Domain::LocalPTYGetWslPath),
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
		] {
			assert_eq!(DecodeOk(WireName, &[]), Expected);

			assert_eq!(
				DecodeOk(WireName, &[json!("ignored"), json!(7)]),

				Expected
			);
		}

		assert_eq!(
			DecodeOk(Wire::Debug_As_Debug_Source_URI, &[]),

			Command::Domain::DebugAsDebugSourceURI {
				source:Value::Null,
				session_id:String::new(),
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::Debug_As_Debug_Source_URI,

				&[json!({
					"source":{ "path":"/tmp/a.rs" },
					"sessionId":"s1",
				})]
			),

			Command::Domain::DebugAsDebugSourceURI {
				source:json!({ "path":"/tmp/a.rs" }),
				session_id:"s1".to_string(),
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::Debug_As_Debug_Source_URI,

				&[json!({ "source":"not-an-object", "session":"s2" })]
			),

			Command::Domain::DebugAsDebugSourceURI {
				source:json!({ "source":"not-an-object", "session":"s2" }),
				session_id:"s2".to_string(),
			}
		);

		assert_eq!(
			DecodeOk(
				Wire::Debug_As_Debug_Source_URI,

				&[json!({ "sourceReference":5 }), json!("s3")]
			),

			Command::Domain::DebugAsDebugSourceURI {
				source:json!({ "sourceReference":5 }),
				session_id:"s3".to_string(),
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
				DecodeOk(Wire::Local_PTY_Start, &Arguments),

				Command::Domain::LocalPTYStart { terminal_id:Expected }
			);

			assert_eq!(
				DecodeOk(Wire::Local_PTY_Free_Port_Kill_Process, &Arguments),

				Command::Domain::LocalPTYFreePortKillProcess { port:Expected }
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
				DecodeOk(
					Wire::Local_PTY_Set_Shell_Integration_Active,

					&Arguments
				),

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

		for WireName in [
			Wire::Local_PTY_Set_Interacted,
			Wire::Local_PTY_Shell_Execution_Start,
			Wire::Local_PTY_Shell_Execution_End,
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
						Wire::Local_PTY_Set_Interacted => {
							Command::Domain::LocalPTYSetInteracted {
								payload:Expected,
							}
						},

						Wire::Local_PTY_Shell_Execution_Start => {
							Command::Domain::LocalPTYShellExecutionStart {
								payload:Expected,
							}
						},

						_ => {
							Command::Domain::LocalPTYShellExecutionEnd {
								payload:Expected,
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
				DecodeOk(Wire::Local_PTY_Update_Property, &Arguments),

				Command::Domain::LocalPTYUpdateProperty {
					terminal_id:ExpectedTerminal,
					property_id:ExpectedProperty,
					value:ExpectedValue,
				}
			);
		}

		for Arguments in [
			Vec::new(),
			vec![json!([{ "id":7 }])],
			vec![json!("not-an-array"), json!("en-US")],
		] {
			assert_eq!(
				DecodeOk(Wire::Local_PTY_Revive_Terminal_Processes, &Arguments),

				Command::Domain::LocalPTYReviveTerminalProcesses {
					arguments:Arguments.clone(),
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
				DecodeOk(Wire::Workspaces_Enter_Workspace, &Arguments),

				Command::Domain::WorkspacesEnterWorkspace {
					target:Expected.clone()
				}
			);

			assert_eq!(
				DecodeOk(
					Wire::Workspaces_Delete_Untitled_Workspace,

					&Arguments
				),

				Command::Domain::WorkspacesDeleteUntitledWorkspace {
					target:Expected,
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
				DecodeOk(Wire::Workspaces_Add_Recently_Opened, &Arguments),

				Command::Domain::WorkspacesAddRecentlyOpened { entries:Expected }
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
				DecodeOk(Wire::Workspaces_Remove_Recently_Opened, &Arguments),

				Command::Domain::WorkspacesRemoveRecentlyOpened { uri:Expected }
			);
		}

		for WireName in [
			Wire::Workspaces_Clear_Recently_Opened,
			Wire::Workspaces_Create_Untitled_Workspace,
		] {
			let Expected = match WireName {
				Wire::Workspaces_Clear_Recently_Opened => {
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
		assert_eq!(Decode::Remaining::Decode(Wire::Commands_Get_All, &[]), Ok(None));

		assert_eq!(Decode::Remaining::Decode("bogus:wire", &[]), Ok(None));

		// --- capability plan covers every new row ---
		for (CapabilityID, WireName) in [
			("commands.execute", Wire::Commands_Execute),
			("commands.executeCommand", Wire::Commands_Execute_Command),
			("debug.asDebugSourceUri", Wire::Debug_As_Debug_Source_URI),
			("decorations.clear", Wire::Decorations_Clear),
			("decorations.getMany", Wire::Decorations_Get_Many),
			("decorations.set", Wire::Decorations_Set),
			("git.cancel", Wire::Git_Cancel),
			("git.checkout", Wire::Git_Checkout),
			("git.clone", Wire::Git_Clone),
			("git.exec", Wire::Git_Exec),
			("git.fetch", Wire::Git_Fetch),
			("git.isAvailable", Wire::Git_Is_Available),
			("git.pull", Wire::Git_Pull),
			("git.push", Wire::Git_Push),
			("git.revListCount", Wire::Git_Rev_List_Count),
			("git.revParse", Wire::Git_Rev_Parse),
			("keybinding.add", Wire::Keybinding_Add),
			("keybinding.evaluateWhen", Wire::Keybinding_Evaluate_When),
			("keybinding.getAll", Wire::Keybinding_Get_All),
			("keybinding.lookup", Wire::Keybinding_Lookup),
			("keybinding.remove", Wire::Keybinding_Remove),
			("keybinding.resolve", Wire::Keybinding_Resolve),
			(
				"localPty.acceptDetachInstanceReply",

				Wire::Local_PTY_Accept_Detach_Instance_Reply,
			),
			("localPty.attachToProcess", Wire::Local_PTY_Attach_To_Process),
			("localPty.clearBuffer", Wire::Local_PTY_Clear_Buffer),
			("localPty.detachFromProcess", Wire::Local_PTY_Detach_From_Process),
			("localPty.getCwd", Wire::Local_PTY_Get_CWD),
			("localPty.getInitialCwd", Wire::Local_PTY_Get_Initial_CWD),
			(
				"localPty.getRevivedPtyNewId",

				Wire::Local_PTY_Get_Revived_PTY_New_ID,
			),
			("localPty.getWslPath", Wire::Local_PTY_Get_WSL_Path),
			("localPty.installAutoReply", Wire::Local_PTY_Install_Auto_Reply),
			("localPty.refreshProperty", Wire::Local_PTY_Refresh_Property),
			(
				"localPty.requestDetachInstance",

				Wire::Local_PTY_Request_Detach_Instance,
			),
			("localPty.sendSignal", Wire::Local_PTY_Send_Signal),
			("localPty.setNextCommandId", Wire::Local_PTY_Set_Next_Command_ID),
			("localPty.setParentWindow", Wire::Local_PTY_Set_Parent_Window),
			("localPty.setUnicodeVersion", Wire::Local_PTY_Set_Unicode_Version),
			("localPty.shutdownAll", Wire::Local_PTY_Shutdown_All),
			(
				"localPty.uninstallAllAutoReplies",

				Wire::Local_PTY_Uninstall_All_Auto_Replies,
			),
			("themes.set", Wire::Themes_Set),
			(
				"localPty.freePortKillProcess",

				Wire::Local_PTY_Free_Port_Kill_Process,
			),
			(
				"localPty.reviveTerminalProcesses",

				Wire::Local_PTY_Revive_Terminal_Processes,
			),
			("localPty.setActive", Wire::Local_PTY_Set_Active),
			("localPty.setCwd", Wire::Local_PTY_Set_CWD),
			("localPty.setInteracted", Wire::Local_PTY_Set_Interacted),
			(
				"localPty.setShellIntegrationActive",

				Wire::Local_PTY_Set_Shell_Integration_Active,
			),
			("localPty.shellExecutionEnd", Wire::Local_PTY_Shell_Execution_End),
			(
				"localPty.shellExecutionStart",

				Wire::Local_PTY_Shell_Execution_Start,
			),
			("localPty.start", Wire::Local_PTY_Start),
			("localPty.updateProperty", Wire::Local_PTY_Update_Property),
			(
				"workspaces.addRecentlyOpened",

				Wire::Workspaces_Add_Recently_Opened,
			),
			(
				"workspaces.clearRecentlyOpened",

				Wire::Workspaces_Clear_Recently_Opened,
			),
			(
				"workspaces.createUntitledWorkspace",

				Wire::Workspaces_Create_Untitled_Workspace,
			),
			(
				"workspaces.deleteUntitledWorkspace",

				Wire::Workspaces_Delete_Untitled_Workspace,
			),
			("workspaces.enterWorkspace", Wire::Workspaces_Enter_Workspace),
			(
				"workspaces.removeRecentlyOpened",

				Wire::Workspaces_Remove_Recently_Opened,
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
				Wire::Commands_Execute,

				vec![json!("workbench.action.reloadWindow")],
			),
			(
				Wire::Commands_Execute_Command,

				vec![json!("workbench.action.reloadWindow")],
			),
			(Wire::Themes_Set, vec![json!("Default Dark Modern")]),
			(Wire::Keybinding_Add, vec![json!("land.test"), json!("ctrl+k")]),
			(Wire::Keybinding_Remove, vec![json!("land.test")]),
			(Wire::Keybinding_Lookup, vec![json!("land.test")]),
			(Wire::Keybinding_Get_All, Vec::new()),
			(Wire::Keybinding_Resolve, vec![json!("ctrl+k")]),
			(Wire::Keybinding_Evaluate_When, vec![json!("editorTextFocus")]),
			(Wire::Local_PTY_Attach_To_Process, vec![json!(1)]),
			(Wire::Local_PTY_Detach_From_Process, vec![json!(1)]),
			(
				Wire::Local_PTY_Get_Revived_PTY_New_ID,

				vec![json!("workspace"), json!(1)],
			),
			(
				Wire::Local_PTY_Install_Auto_Reply,

				vec![json!({ "match":"x", "answer":"y" })],
			),
			(Wire::Local_PTY_Refresh_Property, vec![json!(1), json!(0)]),
			(Wire::Local_PTY_Uninstall_All_Auto_Replies, Vec::new()),
			(Wire::Local_PTY_Get_CWD, vec![json!(1)]),
			(Wire::Local_PTY_Get_Initial_CWD, vec![json!(1)]),
			(Wire::Local_PTY_Send_Signal, vec![json!(1), json!("SIGINT")]),
			(Wire::Local_PTY_Shutdown_All, Vec::new()),
			(Wire::Decorations_Clear, vec![json!("file:///tmp/land/a.rs")]),
			(
				Wire::Decorations_Get_Many,

				vec![json!(["file:///tmp/land/a.rs"])],
			),
			(
				Wire::Decorations_Set,

				vec![json!("file:///tmp/land/a.rs"), json!({ "badge":"x" })],
			),
			(Wire::Git_Cancel, vec![json!("op-1")]),
			(
				Wire::Git_Checkout,

				vec![json!("op-1"), json!("/repo"), json!("main"), json!(true)],
			),
			(
				Wire::Git_Clone,

				vec![
					json!("op-1"),

					json!("https://example.invalid/repo.git"),

					json!("/tmp/repo"),
				],
			),
			(
				Wire::Git_Exec,

				vec![json!({ "Arguments":["status"], "cwd":"/repo" })],
			),
			(Wire::Git_Fetch, vec![json!("op-1"), json!("/repo")]),
			(Wire::Git_Is_Available, Vec::new()),
			(Wire::Git_Pull, vec![json!("op-1"), json!("/repo")]),
			(Wire::Git_Push, vec![json!("op-1"), json!("/repo")]),
			(
				Wire::Git_Rev_List_Count,

				vec![json!("/repo"), json!("main"), json!("HEAD")],
			),
			(Wire::Git_Rev_Parse, vec![json!("/repo"), json!("HEAD")]),
			(Wire::Local_PTY_Free_Port_Kill_Process, vec![json!(70000)]),
			(
				Wire::Local_PTY_Revive_Terminal_Processes,

				vec![json!([{ "id":7 }])],
			),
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
			// Workspace lifecycle/recently-opened rows are exercised only with
			// a detached context here: `Runtime::Execute` answers the missing
			// runtime error before the router runs, so tests never write app
			// data or `RecentlyOpened.json` under the user's home directory.
			(
				Wire::Workspaces_Add_Recently_Opened,

				vec![json!([{ "folderUri":"file:///tmp/land" }])],
			),
			(Wire::Workspaces_Clear_Recently_Opened, Vec::new()),
			(Wire::Workspaces_Create_Untitled_Workspace, Vec::new()),
			(
				Wire::Workspaces_Delete_Untitled_Workspace,

				vec![json!({ "configPath":"/tmp/Untitled.code-workspace" })],
			),
			(
				Wire::Workspaces_Enter_Workspace,

				vec![json!("file:///tmp/land.code-workspace")],
			),
			(
				Wire::Workspaces_Remove_Recently_Opened,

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
				Wire::Local_PTY_Accept_Detach_Instance_Reply,

				Vec::new(),

				Value::Null,
			),
			(Wire::Local_PTY_Clear_Buffer, vec![json!(7)], Value::Null),
			(Wire::Local_PTY_Get_WSL_Path, Vec::new(), Value::Null),
			(Wire::Local_PTY_Request_Detach_Instance, Vec::new(), Value::Null),
			(Wire::Local_PTY_Set_Next_Command_ID, Vec::new(), Value::Null),
			(Wire::Local_PTY_Set_Parent_Window, Vec::new(), Value::Null),
			(Wire::Local_PTY_Set_Unicode_Version, Vec::new(), Value::Null),
			(
				Wire::Debug_As_Debug_Source_URI,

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
