//! # LibraryMountain::IPC::CommandRuntime::Decode::Test: manual domain decode path in both feature configurations
//!
//! ## Contract
//!
//! - Compiled whenever `ReactorDomainCommands` tests are built, with or without
//!   `ReactorCodecs`. The assertions cover the manual typed decode path only,
//!   so they prove the feature-off behavior is unchanged and stay green when
//!   `ReactorCodecs` adds post-decode validation on top.
//!
//! ## Limits
//!
//! - Codec-specific structured errors are covered by `Decode::Validate::Test`
//!   under `ReactorCodecs`.

use serde_json::json;

use crate::IPC::CommandRuntime::{Command, Decode};

#[test]
fn Manual_Decode_Behavior_Is_Unchanged_With_Or_Without_Codecs() {
	use Store::Foundation::Vocabulary::IPC as Wire;

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Environment::Get::Const,
			&[json!("PATH")]
		),
		Ok(Some(Command::Domain::EnvironmentGet { key: "PATH".to_string() }))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Environment::Get::Const, &[]),
		Err("Missing environment key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Environment::Get::Const, &[json!(42)]),
		Err("Argument environment key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Environment::Get::Const, &[json!(null)]),
		Err("Argument environment key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Environment::Get::Const,
			&[json!("PATH"), json!("extra")]
		),
		Ok(Some(Command::Domain::EnvironmentGet { key: "PATH".to_string() }))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Terminal::Show::Const,
			&[json!(5), json!("coerced")]
		),
		Ok(Some(Command::Domain::TerminalShow {
			terminal_id: 5,
			preserve_focus: false,
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Terminal::Dispose::Const, &[]),
		Err("terminal:dispose requires terminal_id as first argument"
			.to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Working_Copy::Set_Dirty::Const, &[]),
		Err("workingCopy:setDirty requires uri".to_string())
	);

	// `Decode::Remaining` rows keep their handler error strings and verbatim
	// argument vectors in both feature configurations.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Commands::Execute::Const,
			&[json!("workbench.action.files.save"), json!("arg"), json!(7)]
		),
		Ok(Some(Command::Domain::CommandsExecute {
			command_id: "workbench.action.files.save".to_string(),
			arguments: vec![json!("arg"), json!(7)],
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Commands::Execute::Const, &[]),
		Err("commands:execute requires string command_id as first argument"
			.to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Keybinding::Add::Const, &[json!("cmd")]),
		Err("keybinding:add requires keybinding".to_string())
	);

	// Literal localPty atoms and debug:asDebugSourceUri keep their handler
	// defaults in both feature configurations.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Local_PTY::Get_CWD::Const, &[json!(7)]),
		Ok(Some(Command::Domain::LocalPTYGetCWD { terminal_id: 7 }))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Local_PTY::Send_Signal::Const,
			&[json!(7), json!(2)]
		),
		Ok(Some(Command::Domain::LocalPTYSendSignal {
			terminal_id: 7,
			signal: "2".to_string(),
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Local_PTY::Set_Unicode_Version::Const,
			&[json!("ignored")]
		),
		Ok(Some(Command::Domain::LocalPTYSetUnicodeVersion))
	);

	// Wave-9 localPty relay rows and workspace lifecycle/recently-opened rows
	// keep their handler defaults in both feature configurations.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Local_PTY::Start::Const, &[json!(7)]),
		Ok(Some(Command::Domain::LocalPTYStart { terminal_id: 7 }))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Local_PTY::Set_Active::Const, &[]),
		Ok(Some(Command::Domain::LocalPTYSetActive { terminal_id: None }))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Local_PTY::Set_CWD::Const,
			&[json!(7), json!("/tmp/land")]
		),
		Ok(Some(Command::Domain::LocalPTYSetCWD {
			terminal_id: 7,
			cwd: "/tmp/land".to_string(),
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Local_PTY::Update_Property::Const,
			&[json!(7), json!(2), json!("build")]
		),
		Ok(Some(Command::Domain::LocalPTYUpdateProperty {
			terminal_id: 7,
			property_id: 2,
			value: "build".to_string(),
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Local_PTY::Shell_Execution_Start::Const,
			&[]
		),
		Ok(Some(Command::Domain::LocalPTYShellExecutionStart {
			payload: serde_json::Value::Null,
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Enter_Workspace::Const,
			&[json!({ "path":"/tmp/land" })]
		),
		Ok(Some(Command::Domain::WorkspacesEnterWorkspace {
			target: json!({ "path":"/tmp/land" }),
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Add_Recently_Opened::Const,
			&[json!([{ "folderUri":"file:///tmp/a" }])]
		),
		Ok(Some(Command::Domain::WorkspacesAddRecentlyOpened {
			entries: vec![json!({ "folderUri":"file:///tmp/a" })],
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Clear_Recently_Opened::Const,
			&[]
		),
		Ok(Some(Command::Domain::WorkspacesClearRecentlyOpened))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Debug::As_Debug_Source_URI::Const,
			&[json!({ "source":{ "path":"/tmp/a.rs" }, "sessionId":"s1" })]
		),
		Ok(Some(Command::Domain::DebugAsDebugSourceURI {
			source: json!({ "path":"/tmp/a.rs" }),
			session_id: "s1".to_string(),
		}))
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			"configuration:notACommand",
			&[json!(42)]
		),
		Ok::<Option<Command::Domain::Enum>, String>(None)
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>("", &[]),
		Ok::<Option<Command::Domain::Enum>, String>(None)
	);
}

use crate::IPC::CommandRuntime::Slice;