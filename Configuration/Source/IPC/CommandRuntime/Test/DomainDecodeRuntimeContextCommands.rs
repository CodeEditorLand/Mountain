//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDecodeRuntimeContextCommands: typed decode for the runtime-dependent rows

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

	// Every runtime-dependent wire decodes to a command whose `wire()` and
	// descriptor agree with the input wire.
	let Cases: [(&str, Vec<Value>); 46] = [
		(Wire::IPC::Commands::Get_All::Const, Vec::new()),
		(Wire::IPC::Commands::Get_Commands::Const, Vec::new()),
		(Wire::IPC::Configuration::Get::Const, vec![json!("editor.tabSize")]),
		(Wire::IPC::Configuration::Get_Value::Const, vec![json!("editor.tabSize")]),
		(Wire::IPC::Configuration::Inspect::Const, vec![json!("editor.tabSize")]),
		(Wire::IPC::Configuration::Lookup::Const, vec![json!("editor.tabSize")]),
		(Wire::IPC::Configuration::Update::Const, vec![json!("editor.tabSize"), json!(4)]),
		(
			Wire::IPC::Configuration::Update_Value::Const,
			vec![json!("editor.tabSize"), json!(4)],
		),
		(Wire::IPC::Workbench::Get_Configuration::Const, Vec::new()),
		(Wire::IPC::Storage::Get::Const, vec![json!("k")]),
		(Wire::IPC::Storage::Set::Const, vec![json!("k"), json!({ "a":1 })]),
		(Wire::IPC::Storage::Delete::Const, vec![json!("k")]),
		(Wire::IPC::Storage::Get_Items::Const, vec![json!({ "workspace":{ "id":"w" } })]),
		(Wire::IPC::Storage::Update_Items::Const, vec![json!({ "insert":{ "k":"v" } })]),
		(Wire::IPC::Storage::Keys::Const, Vec::new()),
		(Wire::IPC::Storage::Is_Used::Const, vec![json!({ "payload":"C:/x" })]),
		(Wire::IPC::Storage::Optimize::Const, Vec::new()),
		(Wire::IPC::Workspaces::Get_Folders::Const, Vec::new()),
		(Wire::IPC::Workspaces::Get_Workspace_Folders::Const, Vec::new()),
		(Wire::IPC::Workspaces::Get_Workspace::Const, Vec::new()),
		(
			Wire::IPC::Workspaces::Add_Folder::Const,
			vec![json!("file:///tmp/land"), json!("land")],
		),
		(
			Wire::IPC::Workspaces::Add_Work_Space_Folders::Const,
			vec![json!("file:///tmp/land")],
		),
		(Wire::IPC::Workspaces::Remove_Folder::Const, vec![json!("file:///tmp/land")]),
		(
			Wire::IPC::Workspaces::Remove_Work_Space_Folders::Const,
			vec![json!("file:///tmp/land")],
		),
		(Wire::IPC::Workspaces::Get_Name::Const, Vec::new()),
		(Wire::IPC::Workspaces::Get_Work_Space_Name::Const, Vec::new()),
		(Wire::IPC::Workspaces::Get_Workspace_Identifier::Const, Vec::new()),
		(Wire::IPC::Workspaces::Get_Dirty_Workspaces::Const, Vec::new()),
		(Wire::IPC::Search::Find_Files::Const, vec![json!("**/*.rs")]),
		(Wire::IPC::Search::File_Search::Const, vec![json!("**/*.rs")]),
		(Wire::IPC::Search::Search_File::Const, vec![json!("**/*.rs")]),
		(Wire::IPC::Search::Find_In_Files::Const, vec![json!("needle")]),
		(Wire::IPC::Search::Text_Search::Const, vec![json!("needle")]),
		(Wire::IPC::Search::Search_Text::Const, vec![json!("needle")]),
		(Wire::IPC::Search::Cancel::Const, vec![json!(7)]),
		(Wire::IPC::Debug::Add_Breakpoints::Const, vec![json!([{ "id":"bp-1" }])]),
		(Wire::IPC::Debug::Get_Breakpoints::Const, Vec::new()),
		(Wire::IPC::Debug::Remove_Breakpoints::Const, vec![json!(["bp-1"])]),
		(Wire::IPC::SCM::Get_Source_Controls::Const, Vec::new()),
		(Wire::IPC::SCM::Set_Active_Provider::Const, vec![json!(7)]),
		(Wire::IPC::Themes::Get_Active::Const, Vec::new()),
		(Wire::IPC::Themes::List::Const, Vec::new()),
		(Wire::IPC::Working_Copy::Get_All_Dirty::Const, Vec::new()),
		(Wire::IPC::Working_Copy::Get_Dirty_Count::Const, Vec::new()),
		(Wire::IPC::Working_Copy::Is_Dirty::Const, vec![json!("file:///tmp/land/a.rs")]),
		(
			Wire::IPC::Working_Copy::Set_Dirty::Const,
			vec![json!("file:///tmp/land/a.rs"), json!(true)],
		),
	];

	for (WireName, Arguments) in Cases {
		let Decoded = DecodeOk(WireName, &Arguments);

		assert_eq!(Decoded.wire(), WireName);

		assert_eq!(Decoded.descriptor().wire, WireName);
	}

	// --- configuration get family: optional JSON key carried verbatim ---
	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Get::Const, &[]),
		Command::Domain::ConfigurationGet { key: Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Get::Const, &[json!(null)]),
		Command::Domain::ConfigurationGet { key: Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Get::Const, &[json!("editor.tabSize")]),
		Command::Domain::ConfigurationGet { key: json!("editor.tabSize") }
	);

	// Non-string keys stay JSON so the existing handler reports its own
	// "Configuration key must be a string" error.
	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Get::Const, &[json!(42)]),
		Command::Domain::ConfigurationGet { key: json!(42) }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Get_Value::Const, &[]),
		Command::Domain::ConfigurationGetValue { key: Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Get_Value::Const, &[json!("a.b")]),
		Command::Domain::ConfigurationGetValue { key: json!("a.b") }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Lookup::Const, &[]),
		Command::Domain::ConfigurationLookup { key: Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Lookup::Const, &[json!("a.b")]),
		Command::Domain::ConfigurationLookup { key: json!("a.b") }
	);

	// --- configuration inspect: optional key and overrides ---
	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Inspect::Const, &[]),
		Command::Domain::ConfigurationInspect {
			key: Value::Null,

			overrides: Value::Null,
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Inspect::Const, &[json!("a.b")]),
		Command::Domain::ConfigurationInspect {
			key: json!("a.b"),

			overrides: Value::Null,
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::IPC::Configuration::Inspect::Const,
			&[json!("a.b"), json!({ "overrideIdentifier":"typescript" })]
		),
		Command::Domain::ConfigurationInspect {
			key: json!("a.b"),

			overrides: json!({ "overrideIdentifier":"typescript" }),
		}
	);

	// --- configuration update family: required string key + JSON value ---
	assert_eq!(
		DecodeOk(Wire::IPC::Configuration::Update::Const, &[json!("a.b"), json!({ "x":1 })]),
		Command::Domain::ConfigurationUpdate {
			key: "a.b".to_string(),

			value: json!({ "x":1 }),
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::IPC::Configuration::Update_Value::Const,
			&[json!("a.b"), json!(null)]
		),
		Command::Domain::ConfigurationUpdateValue {
			key: "a.b".to_string(),

			value: Value::Null,
		}
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Configuration::Update::Const, &[]),
		Err("Missing configuration key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Configuration::Update::Const,
			&[json!("a.b")]
		),
		Err("Missing configuration value".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Configuration::Update::Const,
			&[json!(7), json!(1)]
		),
		Err("Argument configuration key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Configuration::Update_Value::Const, &[]),
		Err("Missing configuration key".to_string())
	);

	// --- workbench:getConfiguration ignores every argument ---
	assert_eq!(
		DecodeOk(Wire::IPC::Workbench::Get_Configuration::Const, &[]),
		Command::Domain::WorkbenchGetConfiguration
	);

	assert_eq!(
		DecodeOk(
			Wire::IPC::Workbench::Get_Configuration::Const,
			&[json!("ignored"), json!(1)]
		),
		Command::Domain::WorkbenchGetConfiguration
	);

	// --- storage get / set / delete ---
	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Get::Const, &[json!("k")]),
		Command::Domain::StorageGet { key: "k".to_string() }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Get::Const, &[]),
		Err("Missing storage key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Get::Const, &[json!(7)]),
		Err("Argument storage key must be a string".to_string())
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Set::Const, &[json!("k"), json!([1, 2])]),
		Command::Domain::StorageSet {
			key: "k".to_string(),
			value: json!([1, 2])
		}
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Set::Const, &[json!("k"), json!(null)]),
		Command::Domain::StorageSet {
			key: "k".to_string(),
			value: Value::Null
		}
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Set::Const, &[json!("k")]),
		Err("Missing storage value".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Set::Const, &[]),
		Err("Missing storage key".to_string())
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Delete::Const, &[json!("k")]),
		Command::Domain::StorageDelete { key: "k".to_string() }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Delete::Const, &[]),
		Err("Missing storage key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Storage::Delete::Const, &[json!(null)]),
		Err("Argument storage key must be a string".to_string())
	);

	// --- storage getItems / updateItems / isUsed: optional JSON request ---
	let StorageBuilders: [(&str, Command::Domain::Enum); 3] = [
		(
			Wire::IPC::Storage::Get_Items::Const,
			Command::Domain::StorageGetItems { request: Value::Null },
		),
		(
			Wire::IPC::Storage::Update_Items::Const,
			Command::Domain::StorageUpdateItems { request: Value::Null },
		),
		(
			Wire::IPC::Storage::Is_Used::Const,
			Command::Domain::StorageIsUsed { request: Value::Null },
		),
	];

	for (WireName, Build) in StorageBuilders {
		assert_eq!(DecodeOk(WireName, &[]), Build);

		assert_eq!(DecodeOk(WireName, &[json!(null)]), Build);
	}

	let Request = json!({ "insert":{ "k":"v" }, "workspace":{ "id":"w" } });

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Get_Items::Const, &[Request.clone()]),
		Command::Domain::StorageGetItems { request: Request.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Update_Items::Const, &[Request.clone()]),
		Command::Domain::StorageUpdateItems { request: Request.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Is_Used::Const, &[json!("C:/x")]),
		Command::Domain::StorageIsUsed { request: json!("C:/x") }
	);

	// --- storage keys / optimize ignore arguments ---
	assert_eq!(DecodeOk(Wire::IPC::Storage::Keys::Const, &[]), Command::Domain::StorageKeys);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Keys::Const, &[json!("ignored")]),
		Command::Domain::StorageKeys
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Optimize::Const, &[]),
		Command::Domain::StorageOptimize
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Storage::Optimize::Const, &[json!("ignored")]),
		Command::Domain::StorageOptimize
	);

	// --- workspace folder reads / identifier / dirty ignore arguments ---
	for (WireName, Expected) in [
		(Wire::IPC::Workspaces::Get_Folders::Const, Command::Domain::WorkspacesGetFolders),
		(
			Wire::IPC::Workspaces::Get_Workspace_Folders::Const,
			Command::Domain::WorkspacesGetWorkspaceFolders,
		),
		(
			Wire::IPC::Workspaces::Get_Workspace::Const,
			Command::Domain::WorkspacesGetWorkspace,
		),
		(Wire::IPC::Workspaces::Get_Name::Const, Command::Domain::WorkspacesGetName),
		(
			Wire::IPC::Workspaces::Get_Work_Space_Name::Const,
			Command::Domain::WorkspacesGetWorkSpaceName,
		),
		(
			Wire::IPC::Workspaces::Get_Workspace_Identifier::Const,
			Command::Domain::WorkspacesGetWorkspaceIdentifier,
		),
		(
			Wire::IPC::Workspaces::Get_Dirty_Workspaces::Const,
			Command::Domain::WorkspacesGetDirtyWorkspaces,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(1)]), Expected);
	}

	// --- workspace folder mutations ---
	assert_eq!(
		DecodeOk(Wire::IPC::Workspaces::Add_Folder::Const, &[json!("file:///tmp/land")]),
		Command::Domain::WorkspacesAddFolder {
			uri: "file:///tmp/land".to_string(),

			name: Value::Null,
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::IPC::Workspaces::Add_Folder::Const,
			&[json!("file:///tmp/land"), json!("land")]
		),
		Command::Domain::WorkspacesAddFolder {
			uri: "file:///tmp/land".to_string(),

			name: json!("land"),
		}
	);

	// A non-string name stays JSON; the handler's `ArgString` coerces it to "".
	assert_eq!(
		DecodeOk(
			Wire::IPC::Workspaces::Add_Folder::Const,
			&[json!("file:///tmp/land"), json!(7)]
		),
		Command::Domain::WorkspacesAddFolder {
			uri: "file:///tmp/land".to_string(),

			name: json!(7),
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::IPC::Workspaces::Add_Work_Space_Folders::Const,
			&[json!("file:///tmp/land")]
		),
		Command::Domain::WorkspacesAddWorkSpaceFolders {
			uri: "file:///tmp/land".to_string(),

			name: Value::Null,
		}
	);

	for WireName in
		[Wire::IPC::Workspaces::Add_Folder::Const, Wire::IPC::Workspaces::Add_Work_Space_Folders::Const]
	{
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]),
			Err("Missing folder uri".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(7)]),
			Err("Argument folder uri must be a string".to_string())
		);
	}

	assert_eq!(
		DecodeOk(Wire::IPC::Workspaces::Remove_Folder::Const, &[json!("file:///tmp/land")]),
		Command::Domain::WorkspacesRemoveFolder {
			uri: "file:///tmp/land".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::IPC::Workspaces::Remove_Work_Space_Folders::Const,
			&[json!("file:///tmp/land")]
		),
		Command::Domain::WorkspacesRemoveWorkSpaceFolders {
			uri: "file:///tmp/land".to_string(),
		}
	);

	for WireName in [
		Wire::IPC::Workspaces::Remove_Folder::Const,
		Wire::IPC::Workspaces::Remove_Work_Space_Folders::Const,
	] {
		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]),
			Err("Missing folder uri".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[json!(null)]),
			Err("Argument folder uri must be a string".to_string())
		);
	}

	// --- search file queries carry the full positional vector verbatim ---
	let FileArguments = vec![
		json!("**/*.rs"),
		json!({ "**/target/**":true }),
		json!(100),
		json!(false),
		json!(true),
	];

	let FileBuilders: [(&str, fn(Vec<Value>) -> Command::Domain::Enum); 3] = [
		(Wire::IPC::Search::Find_Files::Const, |arguments| {
			Command::Domain::SearchFindFiles { arguments }
		}),
		(Wire::IPC::Search::File_Search::Const, |arguments| {
			Command::Domain::SearchFileSearch { arguments }
		}),
		(Wire::IPC::Search::Search_File::Const, |arguments| {
			Command::Domain::SearchSearchFile { arguments }
		}),
	];

	for (WireName, Build) in FileBuilders {
		assert_eq!(
			DecodeOk(WireName, &FileArguments),
			Build(FileArguments.clone())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]),
			Err("Missing include pattern".to_string())
		);
	}

	// --- search text queries keep both shapes verbatim ---
	let ObjectQuery = vec![
		json!({ "pattern":"needle", "isRegExp":false }),
		json!({ "include":["**/*.rs"] }),
		json!("client-1"),
		json!(10),
	];

	let PositionalQuery = vec![
		json!("needle"),
		json!(true),
		json!(false),
		json!(false),
		json!("*.rs"),
		json!("*.lock"),
		json!(50),
		Value::Null,
		json!("client-1"),
		json!(5),
	];

	let TextBuilders: [(&str, fn(Vec<Value>) -> Command::Domain::Enum); 3] = [
		(Wire::IPC::Search::Find_In_Files::Const, |arguments| {
			Command::Domain::SearchFindInFiles { arguments }
		}),
		(Wire::IPC::Search::Text_Search::Const, |arguments| {
			Command::Domain::SearchTextSearch { arguments }
		}),
		(Wire::IPC::Search::Search_Text::Const, |arguments| {
			Command::Domain::SearchSearchText { arguments }
		}),
	];

	for (WireName, Build) in TextBuilders {
		assert_eq!(
			DecodeOk(WireName, &ObjectQuery),
			Build(ObjectQuery.clone())
		);

		assert_eq!(
			DecodeOk(WireName, &PositionalQuery),
			Build(PositionalQuery.clone())
		);

		assert_eq!(
			Decode::Fn::Fn::<Slice::Domain>(WireName, &[]),
			Err("Missing query or pattern".to_string())
		);
	}

	// --- search cancel: optional JSON id ---
	assert_eq!(
		DecodeOk(Wire::IPC::Search::Cancel::Const, &[]),
		Command::Domain::SearchCancel { search_id: Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Search::Cancel::Const, &[json!(7)]),
		Command::Domain::SearchCancel { search_id: json!(7) }
	);

	// A non-numeric id stays JSON and is ignored by the router exactly like
	// the native handler's `as_u64` read.
	assert_eq!(
		DecodeOk(Wire::IPC::Search::Cancel::Const, &[json!("not-an-id")]),
		Command::Domain::SearchCancel { search_id: json!("not-an-id") }
	);

	// --- command listing rows: no arguments, extras ignored ---
	for (WireName, Expected) in [
		(Wire::IPC::Commands::Get_All::Const, Command::Domain::CommandsGetAll),
		(Wire::IPC::Commands::Get_Commands::Const, Command::Domain::CommandsGetCommands),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- debug breakpoints: optional JSON list, [] for absent/null/non-array
	// ---
	let DebugBuilders: [(&str, fn(Value) -> Command::Domain::Enum); 2] = [
		(Wire::IPC::Debug::Add_Breakpoints::Const, |breakpoints| {
			Command::Domain::DebugAddBreakpoints { breakpoints }
		}),
		(Wire::IPC::Debug::Remove_Breakpoints::Const, |breakpoints| {
			Command::Domain::DebugRemoveBreakpoints { breakpoints }
		}),
	];

	for (WireName, Build) in DebugBuilders {
		assert_eq!(DecodeOk(WireName, &[]), Build(json!([])));

		assert_eq!(DecodeOk(WireName, &[json!(null)]), Build(json!([])));

		assert_eq!(
			DecodeOk(WireName, &[json!("not-a-list")]),
			Build(json!([]))
		);

		let List = json!([{ "id":"bp-1", "line":3 }, "bp-2"]);

		assert_eq!(DecodeOk(WireName, &[List.clone()]), Build(List));
	}

	assert_eq!(
		DecodeOk(Wire::IPC::Debug::Get_Breakpoints::Const, &[]),
		Command::Domain::DebugGetBreakpoints
	);

	assert_eq!(
		DecodeOk(Wire::IPC::Debug::Get_Breakpoints::Const, &[json!("ignored"), json!(7)]),
		Command::Domain::DebugGetBreakpoints
	);

	// --- SCM native reads and active-provider mutation ---
	assert_eq!(
		DecodeOk(Wire::IPC::SCM::Get_Source_Controls::Const, &[]),
		Command::Domain::SCMGetSourceControls
	);

	assert_eq!(
		DecodeOk(Wire::IPC::SCM::Get_Source_Controls::Const, &[json!("ignored")]),
		Command::Domain::SCMGetSourceControls
	);

	assert_eq!(
		DecodeOk(Wire::IPC::SCM::Set_Active_Provider::Const, &[]),
		Command::Domain::SCMSetActiveProvider { handle: 0 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::SCM::Set_Active_Provider::Const, &[json!(7)]),
		Command::Domain::SCMSetActiveProvider { handle: 7 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::SCM::Set_Active_Provider::Const, &[json!(-1)]),
		Command::Domain::SCMSetActiveProvider { handle: 0 }
	);

	assert_eq!(
		DecodeOk(Wire::IPC::SCM::Set_Active_Provider::Const, &[json!(7.5)]),
		Command::Domain::SCMSetActiveProvider { handle: 0 }
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::SCM::Set_Active_Provider::Const,
			&[json!("7")]
		),
		Err("Argument handle must be a number".to_string())
	);

	// --- themes: no arguments, extras ignored ---
	for (WireName, Expected) in [
		(Wire::IPC::Themes::Get_Active::Const, Command::Domain::ThemesGetActive),
		(Wire::IPC::Themes::List::Const, Command::Domain::ThemesList),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- workingCopy dirty reads / count: no arguments, extras ignored ---
	for (WireName, Expected) in [
		(
			Wire::IPC::Working_Copy::Get_All_Dirty::Const,
			Command::Domain::WorkingCopyGetAllDirty,
		),
		(
			Wire::IPC::Working_Copy::Get_Dirty_Count::Const,
			Command::Domain::WorkingCopyGetDirtyCount,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- workingCopy:isDirty: optional string URI; a missing URI reproduces
	// the handler's own error ---
	assert_eq!(
		DecodeOk(
			Wire::IPC::Working_Copy::Is_Dirty::Const,
			&[json!("file:///tmp/land/a.rs")]
		),
		Command::Domain::WorkingCopyIsDirty {
			uri: "file:///tmp/land/a.rs".to_string(),
		}
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Working_Copy::Is_Dirty::Const, &[]),
		Err("workingCopy:isDirty requires uri".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Working_Copy::Is_Dirty::Const,
			&[json!(42)]
		),
		Err("Argument uri must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Working_Copy::Is_Dirty::Const,
			&[json!(null)]
		),
		Err("Argument uri must be a string".to_string())
	);

	// --- workingCopy:setDirty: optional URI + optional dirty flag defaulting
	// to true unless it is a JSON boolean (ArgBoolTrue semantics) ---
	for (Arguments, Dirty) in [
		(vec![json!("file:///tmp/land/a.rs")], true),
		(vec![json!("file:///tmp/land/a.rs"), json!(true)], true),
		(vec![json!("file:///tmp/land/a.rs"), json!(false)], false),
		(vec![json!("file:///tmp/land/a.rs"), json!(null)], true),
		(vec![json!("file:///tmp/land/a.rs"), json!("no")], true),
		(vec![json!("file:///tmp/land/a.rs"), json!(0)], true),
	] {
		assert_eq!(
			DecodeOk(Wire::IPC::Working_Copy::Set_Dirty::Const, &Arguments),
			Command::Domain::WorkingCopySetDirty {
				uri: "file:///tmp/land/a.rs".to_string(),

				dirty: Dirty,
			}
		);
	}

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(Wire::IPC::Working_Copy::Set_Dirty::Const, &[]),
		Err("workingCopy:setDirty requires uri".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn::<Slice::Domain>(
			Wire::IPC::Working_Copy::Set_Dirty::Const,
			&[json!(42)]
		),
		Err("Argument uri must be a string".to_string())
	);
}

use crate::IPC::CommandRuntime::Slice;