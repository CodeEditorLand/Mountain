//! # LibraryMountain::IPC::ReactorDomainCommands::Test::DecodeTypedCommands: typed decode per wire

#[test]
fn Fn() {

	use serde_json::{Value, json};

	use Store::Foundation::Vocabulary::IPC as Wire;

	use super::super::{Command, Decode};

	// Argument-free ack wires decode with no arguments and ignore extras.
	for WireName in [
		Wire::Configuration_On_Did_Change,

		Wire::Storage_Close,

		Wire::Search_Clear_Cache,

		Wire::Search_On_Did_Change_Result,

		Wire::Workspaces_Get_Recently_Opened,
	] {
		let Empty =
			Decode::Fn::Fn(WireName, &[]).expect("decode ok").expect("decoded");

		assert_eq!(Empty.wire(), WireName);

		assert_eq!(Empty.descriptor().wire, WireName);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!({ "ignored": true }), json!(7)])
				.expect("decode ok")
				.expect("decoded")
				.wire(),

			WireName
		);
	}

	assert_eq!(
		Decode::Fn::Fn(Wire::Configuration_On_Did_Change, &[]).unwrap(),

		Some(Command::Enum::ConfigurationOnDidChange)
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Close, &[]).unwrap(),

		Some(Command::Enum::StorageClose)
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Search_Clear_Cache, &[]).unwrap(),

		Some(Command::Enum::SearchClearCache)
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Search_On_Did_Change_Result, &[]).unwrap(),

		Some(Command::Enum::SearchOnDidChangeResult)
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Workspaces_Get_Recently_Opened, &[]).unwrap(),

		Some(Command::Enum::WorkspacesGetRecentlyOpened)
	);

	// environment:get decodes its required string key and reports missing or
	// non-string keys.
	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!("editor.tabSize")])
			.unwrap(),

		Some(Command::Enum::EnvironmentGet {
			key:"editor.tabSize".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[]),

		Err("Missing environment key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!(42)]),

		Err("Argument environment key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Environment_Get, &[json!(null)]),

		Err("Argument environment key must be a string".to_string())
	);

	// Storage event wires carry an optional JSON payload verbatim and default
	// an absent payload to null.
	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Log_Storage, &[]).unwrap(),

		Some(Command::Enum::StorageLogStorage { payload:Value::Null })
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_On_Did_Change_Items, &[]).unwrap(),

		Some(Command::Enum::StorageOnDidChangeItems { payload:Value::Null })
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_On_Did_Change_Items, &[json!(null)])
			.unwrap(),

		Some(Command::Enum::StorageOnDidChangeItems { payload:Value::Null })
	);

	for Payload in [
		json!({ "changed": ["a", 1] }),

		json!(["k", 1]),

		json!("text"),

		json!(3),

		json!(true),
	] {
		assert_eq!(
			Decode::Fn::Fn(Wire::Storage_Log_Storage, &[Payload.clone()])
				.unwrap(),

			Some(Command::Enum::StorageLogStorage { payload:Payload })
		);
	}

	// Application-handle-only output rows: optional channel/text strings with
	// the handlers' defaults.
	assert_eq!(
		Decode::Fn::Fn(Wire::Output_Create, &[]).unwrap(),

		Some(Command::Enum::OutputCreate { channel:"Output".to_string() })
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Output_Create, &[json!("Build")]).unwrap(),

		Some(Command::Enum::OutputCreate { channel:"Build".to_string() })
	);

	let OutputSingleBuilders:[(&str, fn(String) -> Command::Enum); 3] = [
		(Wire::Output_Clear, |channel| Command::Enum::OutputClear { channel }),

		(Wire::Output_Dispose, |channel| {
			Command::Enum::OutputDispose { channel }
		}),

		(Wire::Output_Show, |channel| Command::Enum::OutputShow { channel }),
	];

	for (WireName, Build) in OutputSingleBuilders {
		assert_eq!(
			Decode::Fn::Fn(WireName, &[]).unwrap(),

			Some(Build(String::new()))
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!("Build")]).unwrap(),

			Some(Build("Build".to_string()))
		);
	}

	let OutputPairBuilders:[(&str, fn(String, String) -> Command::Enum); 2] = [
		(Wire::Output_Append_Line, |channel, text| {
			Command::Enum::OutputAppendLine { channel, text }
		}),

		(Wire::Output_Replace, |channel, text| {
			Command::Enum::OutputReplace { channel, text }
		}),
	];

	for (WireName, Build) in OutputPairBuilders {
		assert_eq!(
			Decode::Fn::Fn(WireName, &[]).unwrap(),

			Some(Build(String::new(), String::new()))
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!("Build"), json!("done")]).unwrap(),

			Some(Build("Build".to_string(), "done".to_string()))
		);
	}

	assert_eq!(
		Decode::Fn::Fn(Wire::Output_Create, &[json!(42)]),

		Err("Argument channel must be a string".to_string())
	);

	// Notification rows: optional strings, bool and JSON actions.
	assert_eq!(
		Decode::Fn::Fn(Wire::Notification_Show, &[]).unwrap(),

		Some(Command::Enum::NotificationShow {
			message:String::new(),
			severity:"info".to_string(),
			actions:json!([]),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Notification_Show,

			&[
				json!("Build failed"),

				json!("error"),

				json!([{ "title":"Retry" }])
			]
		)
		.unwrap(),

		Some(Command::Enum::NotificationShow {
			message:"Build failed".to_string(),
			severity:"error".to_string(),
			actions:json!([{ "title":"Retry" }]),
		})
	);

	// A non-array actions value is passed through verbatim; only null or a
	// missing argument becomes [].
	assert_eq!(
		Decode::Fn::Fn(
			Wire::Notification_Show,

			&[json!("m"), json!("warn"), json!("not-an-array")]
		)
		.unwrap(),

		Some(Command::Enum::NotificationShow {
			message:"m".to_string(),
			severity:"warn".to_string(),
			actions:json!("not-an-array"),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Notification_Show_Progress, &[]).unwrap(),

		Some(Command::Enum::NotificationShowProgress {
			title:String::new(),
			cancellable:false,
		})
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Notification_Show_Progress,

			&[json!("Indexing"), json!(true)]
		)
		.unwrap(),

		Some(Command::Enum::NotificationShowProgress {
			title:"Indexing".to_string(),
			cancellable:true,
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Notification_Update_Progress, &[]).unwrap(),

		Some(Command::Enum::NotificationUpdateProgress {
			id:String::new(),
			increment:0.0,
			message:String::new(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Notification_Update_Progress,

			&[json!("progress-1"), json!(25), json!("halfway")]
		)
		.unwrap(),

		Some(Command::Enum::NotificationUpdateProgress {
			id:"progress-1".to_string(),
			increment:25.0,
			message:"halfway".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Notification_Update_Progress,

			&[json!("p"), json!(1.5)]
		)
		.unwrap(),

		Some(Command::Enum::NotificationUpdateProgress {
			id:"p".to_string(),
			increment:1.5,
			message:String::new(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Notification_End_Progress, &[json!("progress-1")])
			.unwrap(),

		Some(Command::Enum::NotificationEndProgress {
			id:"progress-1".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Notification_End_Progress, &[]).unwrap(),

		Some(Command::Enum::NotificationEndProgress { id:String::new() })
	);

	// Progress rows: optional location (default "notification"), title and
	// cancellable flag.
	assert_eq!(
		Decode::Fn::Fn(Wire::Progress_Begin, &[]).unwrap(),

		Some(Command::Enum::ProgressBegin {
			location:"notification".to_string(),
			title:String::new(),
			cancellable:false,
		})
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Progress_Begin,

			&[json!("window"), json!("Loading"), json!(true)]
		)
		.unwrap(),

		Some(Command::Enum::ProgressBegin {
			location:"window".to_string(),
			title:"Loading".to_string(),
			cancellable:true,
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Progress_End, &[json!("progress-2")]).unwrap(),

		Some(Command::Enum::ProgressEnd { id:"progress-2".to_string() })
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Progress_End, &[]).unwrap(),

		Some(Command::Enum::ProgressEnd { id:String::new() })
	);

	// window:setTitle: optional title string (default "").
	assert_eq!(
		Decode::Fn::Fn(Wire::Window_Set_Title, &[]).unwrap(),

		Some(Command::Enum::WindowSetTitle { title:String::new() })
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Window_Set_Title, &[json!("Land")]).unwrap(),

		Some(Command::Enum::WindowSetTitle { title:"Land".to_string() })
	);

	// Wave-9 localPty relay rows and workspace lifecycle/recently-opened rows
	// decode through `Remaining::Decode` into their typed commands.
	assert_eq!(
		Decode::Fn::Fn(Wire::Local_PTY_Start, &[json!(7)]).unwrap(),

		Some(Command::Enum::LocalPTYStart { terminal_id:7 })
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Local_PTY_Update_Property,

			&[json!(7), json!(2), json!("build")]
		)
		.unwrap(),

		Some(Command::Enum::LocalPTYUpdateProperty {
			terminal_id:7,
			property_id:2,
			value:"build".to_string(),
		})
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Workspaces_Create_Untitled_Workspace, &[])
			.unwrap(),

		Some(Command::Enum::WorkspacesCreateUntitledWorkspace)
	);

	assert_eq!(
		Decode::Fn::Fn(
			Wire::Workspaces_Add_Recently_Opened,

			&[json!([{ "folderUri":"file:///tmp/a" }])]
		)
		.unwrap(),

		Some(Command::Enum::WorkspacesAddRecentlyOpened {
			entries:vec![json!({ "folderUri":"file:///tmp/a" })],
		})
	);

	// Unknown wires decode to None and never error.
	for Unsupported in [
		"decorations:get",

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
			Decode::Fn::Fn(Unsupported, &[json!("x"), json!(1)]),

			Ok(None),

			"{Unsupported} must decode to None"
		);
	}
}
