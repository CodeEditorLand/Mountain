//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDecodeTypedCommands: typed decode per wire

#[test]
fn Fn() {
	use serde_json::{Value, json};
	use Store::Foundation::Vocabulary::IPC as Wire;

	use super::super::{Command, Decode};

	// Argument-free ack wires decode with no arguments and ignore extras.
	for WireName in [
		Wire::IPC::Configuration::On_Did_Change::Const,
		Wire::IPC::Storage::Close::Const,
		Wire::IPC::Search::Clear_Cache::Const,
		Wire::IPC::Search::On_Did_Change_Result::Const,
		Wire::IPC::Workspaces::Get_Recently_Opened::Const,
	] {
		let Empty = Decode::Fn::Fn::<Slice::Domain>(WireName, &[])
			.expect("decode ok")
			.expect("decoded");

		assert_eq!(Empty.wire(), WireName);

		assert_eq!(Empty.descriptor().wire, WireName);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(
				WireName,
				&[json!({ "ignored": true }), json!(7)]
			)
			.expect("decode ok")
			.expect("decoded")
			.wire(),
			WireName
		);
	}

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Configuration::On_Did_Change::Const, &[])
			.unwrap(),
		Some(Command::Domain::ConfigurationOnDidChange)
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Close::Const, &[]).unwrap(),
		Some(Command::Domain::StorageClose)
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Search::Clear_Cache::Const, &[]).unwrap(),
		Some(Command::Domain::SearchClearCache)
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Search::On_Did_Change_Result::Const, &[])
			.unwrap(),
		Some(Command::Domain::SearchOnDidChangeResult)
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Get_Recently_Opened::Const,
			&[]
		)
		.unwrap(),
		Some(Command::Domain::WorkspacesGetRecentlyOpened)
	);

	// environment:get decodes its required string key and reports missing or
	// non-string keys.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Environment::Get::Const,
			&[json!("editor.tabSize")]
		)
		.unwrap(),
		Some(Command::Domain::EnvironmentGet {
			key: "editor.tabSize".to_string(),
		})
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

	// Storage event wires carry an optional JSON payload verbatim and default
	// an absent payload to null.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Log_Storage::Const, &[])
			.unwrap(),
		Some(Command::Domain::StorageLogStorage { payload: Value::Null })
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::On_Did_Change_Items::Const, &[])
			.unwrap(),
		Some(Command::Domain::StorageOnDidChangeItems { payload: Value::Null })
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Storage::On_Did_Change_Items::Const,
			&[json!(null)]
		)
		.unwrap(),
		Some(Command::Domain::StorageOnDidChangeItems { payload: Value::Null })
	);

	for Payload in [
		json!({ "changed": ["a", 1] }),
		json!(["k", 1]),
		json!("text"),
		json!(3),
		json!(true),
	] {
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(
				Wire::IPC::Storage::Log_Storage::Const,
				&[Payload.clone()]
			)
			.unwrap(),
			Some(Command::Domain::StorageLogStorage { payload: Payload })
		);
	}

	// Application-handle-only output rows: optional channel/text strings with
	// the handlers' defaults.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Output::Create::Const, &[]).unwrap(),
		Some(Command::Domain::OutputCreate { channel: "Output".to_string() })
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Output::Create::Const, &[json!("Build")])
			.unwrap(),
		Some(Command::Domain::OutputCreate { channel: "Build".to_string() })
	);

	let OutputSingleBuilders: [(&str, fn(String) -> Command::Domain::Enum); 3] = [
		(Wire::IPC::Output::Clear::Const, |channel| {
			Command::Domain::OutputClear { channel }
		}),
		(Wire::IPC::Output::Dispose::Const, |channel| {
			Command::Domain::OutputDispose { channel }
		}),
		(Wire::IPC::Output::Show::Const, |channel| Command::Domain::OutputShow { channel }),
	];

	for (WireName, Build) in OutputSingleBuilders {
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]).unwrap(),
			Some(Build(String::new()))
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!("Build")])
				.unwrap(),
			Some(Build("Build".to_string()))
		);
	}

	let OutputPairBuilders: [(
		&str,
		fn(String, String) -> Command::Domain::Enum,
	); 2] = [
		(Wire::IPC::Output::Append_Line::Const, |channel, text| {
			Command::Domain::OutputAppendLine { channel, text }
		}),
		(Wire::IPC::Output::Replace::Const, |channel, text| {
			Command::Domain::OutputReplace { channel, text }
		}),
	];

	for (WireName, Build) in OutputPairBuilders {
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]).unwrap(),
			Some(Build(String::new(), String::new()))
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(
				WireName,
				&[json!("Build"), json!("done")]
			)
			.unwrap(),
			Some(Build("Build".to_string(), "done".to_string()))
		);
	}

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Output::Create::Const, &[json!(42)]),
		Err("Argument channel must be a string".to_string())
	);

	// Notification rows: optional strings, bool and JSON actions.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Notification::Show::Const, &[]).unwrap(),
		Some(Command::Domain::NotificationShow {
			message: String::new(),
			severity: "info".to_string(),
			actions: json!([]),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::Show::Const,
			&[
				json!("Build failed"),
				json!("error"),
				json!([{ "title":"Retry" }])
			]
		)
		.unwrap(),
		Some(Command::Domain::NotificationShow {
			message: "Build failed".to_string(),
			severity: "error".to_string(),
			actions: json!([{ "title":"Retry" }]),
		})
	);

	// A non-array actions value is passed through verbatim; only null or a
	// missing argument becomes [].
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::Show::Const,
			&[json!("m"), json!("warn"), json!("not-an-array")]
		)
		.unwrap(),
		Some(Command::Domain::NotificationShow {
			message: "m".to_string(),
			severity: "warn".to_string(),
			actions: json!("not-an-array"),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Notification::Show_Progress::Const, &[])
			.unwrap(),
		Some(Command::Domain::NotificationShowProgress {
			title: String::new(),
			cancellable: false,
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::Show_Progress::Const,
			&[json!("Indexing"), json!(true)]
		)
		.unwrap(),
		Some(Command::Domain::NotificationShowProgress {
			title: "Indexing".to_string(),
			cancellable: true,
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::Update_Progress::Const,
			&[]
		)
		.unwrap(),
		Some(Command::Domain::NotificationUpdateProgress {
			id: String::new(),
			increment: 0.0,
			message: String::new(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::Update_Progress::Const,
			&[json!("progress-1"), json!(25), json!("halfway")]
		)
		.unwrap(),
		Some(Command::Domain::NotificationUpdateProgress {
			id: "progress-1".to_string(),
			increment: 25.0,
			message: "halfway".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::Update_Progress::Const,
			&[json!("p"), json!(1.5)]
		)
		.unwrap(),
		Some(Command::Domain::NotificationUpdateProgress {
			id: "p".to_string(),
			increment: 1.5,
			message: String::new(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Notification::End_Progress::Const,
			&[json!("progress-1")]
		)
		.unwrap(),
		Some(Command::Domain::NotificationEndProgress {
			id: "progress-1".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Notification::End_Progress::Const, &[])
			.unwrap(),
		Some(Command::Domain::NotificationEndProgress { id: String::new() })
	);

	// Progress rows: optional location (default "notification"), title and
	// cancellable flag.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Progress::Begin::Const, &[]).unwrap(),
		Some(Command::Domain::ProgressBegin {
			location: "notification".to_string(),
			title: String::new(),
			cancellable: false,
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Progress::Begin::Const,
			&[json!("window"), json!("Loading"), json!(true)]
		)
		.unwrap(),
		Some(Command::Domain::ProgressBegin {
			location: "window".to_string(),
			title: "Loading".to_string(),
			cancellable: true,
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Progress::End::Const,
			&[json!("progress-2")]
		)
		.unwrap(),
		Some(Command::Domain::ProgressEnd { id: "progress-2".to_string() })
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Progress::End::Const, &[]).unwrap(),
		Some(Command::Domain::ProgressEnd { id: String::new() })
	);

	// window:setTitle: optional title string (default "").
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Window::Set_Title::Const, &[]).unwrap(),
		Some(Command::Domain::WindowSetTitle { title: String::new() })
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Window::Set_Title::Const,
			&[json!("Land")]
		)
		.unwrap(),
		Some(Command::Domain::WindowSetTitle { title: "Land".to_string() })
	);

	// Wave-9 localPty relay rows and workspace lifecycle/recently-opened rows
	// decode through `Decode::Remaining` into their typed commands.
	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Local_PTY::Start::Const, &[json!(7)])
			.unwrap(),
		Some(Command::Domain::LocalPTYStart { terminal_id: 7 })
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Local_PTY::Update_Property::Const,
			&[json!(7), json!(2), json!("build")]
		)
		.unwrap(),
		Some(Command::Domain::LocalPTYUpdateProperty {
			terminal_id: 7,
			property_id: 2,
			value: "build".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Create_Untitled_Workspace::Const,
			&[]
		)
		.unwrap(),
		Some(Command::Domain::WorkspacesCreateUntitledWorkspace)
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Workspaces::Add_Recently_Opened::Const,
			&[json!([{ "folderUri":"file:///tmp/a" }])]
		)
		.unwrap(),
		Some(Command::Domain::WorkspacesAddRecentlyOpened {
			entries: vec![json!({ "folderUri":"file:///tmp/a" })],
		})
	);

	// Unknown wires decode to None and never error.
	for Unsupported in [
		"decorations:get",
		"tasks:executeTask",
		"tasks:getTaskExecution",
		"tasks:getTasks",
		"tasks:fetchTasks",
		"tasks:taskExecutions",
		"quickInput:showInputBox",
		"quickInput:showQuickPick",
		"terminal:layoutInfo",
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
		"bogus:wire",
	] {
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(
				Unsupported,
				&[json!("x"), json!(1)]
			),
			Ok(None),
			"{Unsupported} must decode to None"
		);
	}
}

use crate::IPC::CommandRuntime::Slice;