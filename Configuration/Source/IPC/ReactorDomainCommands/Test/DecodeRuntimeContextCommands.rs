//! # LibraryMountain::IPC::ReactorDomainCommands::Test::DecodeRuntimeContextCommands: typed decode for the runtime-dependent rows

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

	// Every runtime-dependent wire decodes to a command whose `wire()` and
	// descriptor agree with the input wire.
	let Cases:[(&str, Vec<Value>); 46] = [
		(Wire::Commands_Get_All, Vec::new()),

		(Wire::Commands_Get_Commands, Vec::new()),

		(Wire::Configuration_Get, vec![json!("editor.tabSize")]),

		(Wire::Configuration_Get_Value, vec![json!("editor.tabSize")]),

		(Wire::Configuration_Inspect, vec![json!("editor.tabSize")]),

		(Wire::Configuration_Lookup, vec![json!("editor.tabSize")]),

		(Wire::Configuration_Update, vec![json!("editor.tabSize"), json!(4)]),

		(
			Wire::Configuration_Update_Value,

			vec![json!("editor.tabSize"), json!(4)],
		),

		(Wire::Workbench_Get_Configuration, Vec::new()),

		(Wire::Storage_Get, vec![json!("k")]),

		(Wire::Storage_Set, vec![json!("k"), json!({ "a":1 })]),

		(Wire::Storage_Delete, vec![json!("k")]),

		(Wire::Storage_Get_Items, vec![json!({ "workspace":{ "id":"w" } })]),

		(Wire::Storage_Update_Items, vec![json!({ "insert":{ "k":"v" } })]),

		(Wire::Storage_Keys, Vec::new()),

		(Wire::Storage_Is_Used, vec![json!({ "payload":"C:/x" })]),

		(Wire::Storage_Optimize, Vec::new()),

		(Wire::Workspaces_Get_Folders, Vec::new()),

		(Wire::Workspaces_Get_Workspace_Folders, Vec::new()),

		(Wire::Workspaces_Get_Workspace, Vec::new()),

		(
			Wire::Workspaces_Add_Folder,

			vec![json!("file:///tmp/land"), json!("land")],
		),

		(
			Wire::Workspaces_Add_Work_Space_Folders,

			vec![json!("file:///tmp/land")],
		),

		(Wire::Workspaces_Remove_Folder, vec![json!("file:///tmp/land")]),

		(
			Wire::Workspaces_Remove_Work_Space_Folders,

			vec![json!("file:///tmp/land")],
		),

		(Wire::Workspaces_Get_Name, Vec::new()),

		(Wire::Workspaces_Get_Work_Space_Name, Vec::new()),

		(Wire::Workspaces_Get_Workspace_Identifier, Vec::new()),

		(Wire::Workspaces_Get_Dirty_Workspaces, Vec::new()),

		(Wire::Search_Find_Files, vec![json!("**/*.rs")]),

		(Wire::Search_File_Search, vec![json!("**/*.rs")]),

		(Wire::Search_Search_File, vec![json!("**/*.rs")]),

		(Wire::Search_Find_In_Files, vec![json!("needle")]),

		(Wire::Search_Text_Search, vec![json!("needle")]),

		(Wire::Search_Search_Text, vec![json!("needle")]),

		(Wire::Search_Cancel, vec![json!(7)]),

		(Wire::Debug_Add_Breakpoints, vec![json!([{ "id":"bp-1" }])]),

		(Wire::Debug_Get_Breakpoints, Vec::new()),

		(Wire::Debug_Remove_Breakpoints, vec![json!(["bp-1"])]),

		(Wire::SCM_Get_Source_Controls, Vec::new()),

		(Wire::SCM_Set_Active_Provider, vec![json!(7)]),

		(Wire::Themes_Get_Active, Vec::new()),

		(Wire::Themes_List, Vec::new()),

		(Wire::Working_Copy_Get_All_Dirty, Vec::new()),

		(Wire::Working_Copy_Get_Dirty_Count, Vec::new()),

		(Wire::Working_Copy_Is_Dirty, vec![json!("file:///tmp/land/a.rs")]),

		(
			Wire::Working_Copy_Set_Dirty,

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
		DecodeOk(Wire::Configuration_Get, &[]),

		Command::Enum::ConfigurationGet { key:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Get, &[json!(null)]),

		Command::Enum::ConfigurationGet { key:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Get, &[json!("editor.tabSize")]),

		Command::Enum::ConfigurationGet { key:json!("editor.tabSize") }
	);

	// Non-string keys stay JSON so the existing handler reports its own
	// "Configuration key must be a string" error.
	assert_eq!(
		DecodeOk(Wire::Configuration_Get, &[json!(42)]),

		Command::Enum::ConfigurationGet { key:json!(42) }
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Get_Value, &[]),

		Command::Enum::ConfigurationGetValue { key:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Get_Value, &[json!("a.b")]),

		Command::Enum::ConfigurationGetValue { key:json!("a.b") }
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Lookup, &[]),

		Command::Enum::ConfigurationLookup { key:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Lookup, &[json!("a.b")]),

		Command::Enum::ConfigurationLookup { key:json!("a.b") }
	);

	// --- configuration inspect: optional key and overrides ---
	assert_eq!(
		DecodeOk(Wire::Configuration_Inspect, &[]),

		Command::Enum::ConfigurationInspect {
			key:Value::Null,

			overrides:Value::Null,
		}
	);

	assert_eq!(
		DecodeOk(Wire::Configuration_Inspect, &[json!("a.b")]),

		Command::Enum::ConfigurationInspect {
			key:json!("a.b"),

			overrides:Value::Null,
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::Configuration_Inspect,

			&[json!("a.b"), json!({ "overrideIdentifier":"typescript" })]
		),

		Command::Enum::ConfigurationInspect {
			key:json!("a.b"),

			overrides:json!({ "overrideIdentifier":"typescript" }),
		}
	);

	// --- configuration update family: required string key + JSON value ---
	assert_eq!(
		DecodeOk(Wire::Configuration_Update, &[json!("a.b"), json!({ "x":1 })]),

		Command::Enum::ConfigurationUpdate {
			key:"a.b".to_string(),

			value:json!({ "x":1 }),
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::Configuration_Update_Value,

			&[json!("a.b"), json!(null)]
		),

		Command::Enum::ConfigurationUpdateValue {
			key:"a.b".to_string(),

			value:Value::Null,
		}
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Configuration_Update, &[]),

		Err("Missing configuration key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Configuration_Update, &[json!("a.b")]),

		Err("Missing configuration value".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Configuration_Update, &[json!(7), json!(1)]),

		Err("Argument configuration key must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Configuration_Update_Value, &[]),

		Err("Missing configuration key".to_string())
	);

	// --- workbench:getConfiguration ignores every argument ---
	assert_eq!(
		DecodeOk(Wire::Workbench_Get_Configuration, &[]),

		Command::Enum::WorkbenchGetConfiguration
	);

	assert_eq!(
		DecodeOk(
			Wire::Workbench_Get_Configuration,

			&[json!("ignored"), json!(1)]
		),

		Command::Enum::WorkbenchGetConfiguration
	);

	// --- storage get / set / delete ---
	assert_eq!(
		DecodeOk(Wire::Storage_Get, &[json!("k")]),

		Command::Enum::StorageGet { key:"k".to_string() }
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Get, &[]),

		Err("Missing storage key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Get, &[json!(7)]),

		Err("Argument storage key must be a string".to_string())
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Set, &[json!("k"), json!([1, 2])]),

		Command::Enum::StorageSet { key:"k".to_string(), value:json!([1, 2]) }
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Set, &[json!("k"), json!(null)]),

		Command::Enum::StorageSet { key:"k".to_string(), value:Value::Null }
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Set, &[json!("k")]),

		Err("Missing storage value".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Set, &[]),

		Err("Missing storage key".to_string())
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Delete, &[json!("k")]),

		Command::Enum::StorageDelete { key:"k".to_string() }
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Delete, &[]),

		Err("Missing storage key".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Storage_Delete, &[json!(null)]),

		Err("Argument storage key must be a string".to_string())
	);

	// --- storage getItems / updateItems / isUsed: optional JSON request ---
	let StorageBuilders:[(&str, Command::Enum); 3] = [
		(
			Wire::Storage_Get_Items,

			Command::Enum::StorageGetItems { request:Value::Null },
		),

		(
			Wire::Storage_Update_Items,

			Command::Enum::StorageUpdateItems { request:Value::Null },
		),

		(
			Wire::Storage_Is_Used,

			Command::Enum::StorageIsUsed { request:Value::Null },
		),
	];

	for (WireName, Build) in StorageBuilders {
		assert_eq!(DecodeOk(WireName, &[]), Build);

		assert_eq!(DecodeOk(WireName, &[json!(null)]), Build);
	}

	let Request = json!({ "insert":{ "k":"v" }, "workspace":{ "id":"w" } });

	assert_eq!(
		DecodeOk(Wire::Storage_Get_Items, &[Request.clone()]),

		Command::Enum::StorageGetItems { request:Request.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Update_Items, &[Request.clone()]),

		Command::Enum::StorageUpdateItems { request:Request.clone() }
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Is_Used, &[json!("C:/x")]),

		Command::Enum::StorageIsUsed { request:json!("C:/x") }
	);

	// --- storage keys / optimize ignore arguments ---
	assert_eq!(DecodeOk(Wire::Storage_Keys, &[]), Command::Enum::StorageKeys);

	assert_eq!(
		DecodeOk(Wire::Storage_Keys, &[json!("ignored")]),

		Command::Enum::StorageKeys
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Optimize, &[]),

		Command::Enum::StorageOptimize
	);

	assert_eq!(
		DecodeOk(Wire::Storage_Optimize, &[json!("ignored")]),

		Command::Enum::StorageOptimize
	);

	// --- workspace folder reads / identifier / dirty ignore arguments ---
	for (WireName, Expected) in [
		(Wire::Workspaces_Get_Folders, Command::Enum::WorkspacesGetFolders),

		(
			Wire::Workspaces_Get_Workspace_Folders,

			Command::Enum::WorkspacesGetWorkspaceFolders,
		),

		(Wire::Workspaces_Get_Workspace, Command::Enum::WorkspacesGetWorkspace),

		(Wire::Workspaces_Get_Name, Command::Enum::WorkspacesGetName),

		(
			Wire::Workspaces_Get_Work_Space_Name,

			Command::Enum::WorkspacesGetWorkSpaceName,
		),

		(
			Wire::Workspaces_Get_Workspace_Identifier,

			Command::Enum::WorkspacesGetWorkspaceIdentifier,
		),

		(
			Wire::Workspaces_Get_Dirty_Workspaces,

			Command::Enum::WorkspacesGetDirtyWorkspaces,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(1)]), Expected);
	}

	// --- workspace folder mutations ---
	assert_eq!(
		DecodeOk(Wire::Workspaces_Add_Folder, &[json!("file:///tmp/land")]),

		Command::Enum::WorkspacesAddFolder {
			uri:"file:///tmp/land".to_string(),

			name:Value::Null,
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::Workspaces_Add_Folder,

			&[json!("file:///tmp/land"), json!("land")]
		),

		Command::Enum::WorkspacesAddFolder {
			uri:"file:///tmp/land".to_string(),

			name:json!("land"),
		}
	);

	// A non-string name stays JSON; the handler's `ArgString` coerces it to "".
	assert_eq!(
		DecodeOk(
			Wire::Workspaces_Add_Folder,

			&[json!("file:///tmp/land"), json!(7)]
		),

		Command::Enum::WorkspacesAddFolder {
			uri:"file:///tmp/land".to_string(),

			name:json!(7),
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::Workspaces_Add_Work_Space_Folders,

			&[json!("file:///tmp/land")]
		),

		Command::Enum::WorkspacesAddWorkSpaceFolders {
			uri:"file:///tmp/land".to_string(),

			name:Value::Null,
		}
	);

	for WireName in
		[Wire::Workspaces_Add_Folder, Wire::Workspaces_Add_Work_Space_Folders]
	{
		assert_eq!(
			Decode::Fn::Fn(WireName, &[]),

			Err("Missing folder uri".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!(7)]),

			Err("Argument folder uri must be a string".to_string())
		);
	}

	assert_eq!(
		DecodeOk(Wire::Workspaces_Remove_Folder, &[json!("file:///tmp/land")]),

		Command::Enum::WorkspacesRemoveFolder {
			uri:"file:///tmp/land".to_string(),
		}
	);

	assert_eq!(
		DecodeOk(
			Wire::Workspaces_Remove_Work_Space_Folders,

			&[json!("file:///tmp/land")]
		),

		Command::Enum::WorkspacesRemoveWorkSpaceFolders {
			uri:"file:///tmp/land".to_string(),
		}
	);

	for WireName in [
		Wire::Workspaces_Remove_Folder,

		Wire::Workspaces_Remove_Work_Space_Folders,
	] {
		assert_eq!(
			Decode::Fn::Fn(WireName, &[]),

			Err("Missing folder uri".to_string())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[json!(null)]),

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

	let FileBuilders:[(&str, fn(Vec<Value>) -> Command::Enum); 3] = [
		(Wire::Search_Find_Files, |arguments| {
			Command::Enum::SearchFindFiles { arguments }
		}),

		(Wire::Search_File_Search, |arguments| {
			Command::Enum::SearchFileSearch { arguments }
		}),

		(Wire::Search_Search_File, |arguments| {
			Command::Enum::SearchSearchFile { arguments }
		}),
	];

	for (WireName, Build) in FileBuilders {
		assert_eq!(
			DecodeOk(WireName, &FileArguments),

			Build(FileArguments.clone())
		);

		assert_eq!(
			Decode::Fn::Fn(WireName, &[]),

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

	let TextBuilders:[(&str, fn(Vec<Value>) -> Command::Enum); 3] = [
		(Wire::Search_Find_In_Files, |arguments| {
			Command::Enum::SearchFindInFiles { arguments }
		}),

		(Wire::Search_Text_Search, |arguments| {
			Command::Enum::SearchTextSearch { arguments }
		}),

		(Wire::Search_Search_Text, |arguments| {
			Command::Enum::SearchSearchText { arguments }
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
			Decode::Fn::Fn(WireName, &[]),

			Err("Missing query or pattern".to_string())
		);
	}

	// --- search cancel: optional JSON id ---
	assert_eq!(
		DecodeOk(Wire::Search_Cancel, &[]),

		Command::Enum::SearchCancel { search_id:Value::Null }
	);

	assert_eq!(
		DecodeOk(Wire::Search_Cancel, &[json!(7)]),

		Command::Enum::SearchCancel { search_id:json!(7) }
	);

	// A non-numeric id stays JSON and is ignored by the router exactly like
	// the native handler's `as_u64` read.
	assert_eq!(
		DecodeOk(Wire::Search_Cancel, &[json!("not-an-id")]),

		Command::Enum::SearchCancel { search_id:json!("not-an-id") }
	);

	// --- command listing rows: no arguments, extras ignored ---
	for (WireName, Expected) in [
		(Wire::Commands_Get_All, Command::Enum::CommandsGetAll),

		(Wire::Commands_Get_Commands, Command::Enum::CommandsGetCommands),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- debug breakpoints: optional JSON list, [] for absent/null/non-array
	// ---
	let DebugBuilders:[(&str, fn(Value) -> Command::Enum); 2] = [
		(Wire::Debug_Add_Breakpoints, |breakpoints| {
			Command::Enum::DebugAddBreakpoints { breakpoints }
		}),

		(Wire::Debug_Remove_Breakpoints, |breakpoints| {
			Command::Enum::DebugRemoveBreakpoints { breakpoints }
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
		DecodeOk(Wire::Debug_Get_Breakpoints, &[]),

		Command::Enum::DebugGetBreakpoints
	);

	assert_eq!(
		DecodeOk(Wire::Debug_Get_Breakpoints, &[json!("ignored"), json!(7)]),

		Command::Enum::DebugGetBreakpoints
	);

	// --- SCM native reads and active-provider mutation ---
	assert_eq!(
		DecodeOk(Wire::SCM_Get_Source_Controls, &[]),

		Command::Enum::SCMGetSourceControls
	);

	assert_eq!(
		DecodeOk(Wire::SCM_Get_Source_Controls, &[json!("ignored")]),

		Command::Enum::SCMGetSourceControls
	);

	assert_eq!(
		DecodeOk(Wire::SCM_Set_Active_Provider, &[]),

		Command::Enum::SCMSetActiveProvider { handle:0 }
	);

	assert_eq!(
		DecodeOk(Wire::SCM_Set_Active_Provider, &[json!(7)]),

		Command::Enum::SCMSetActiveProvider { handle:7 }
	);

	assert_eq!(
		DecodeOk(Wire::SCM_Set_Active_Provider, &[json!(-1)]),

		Command::Enum::SCMSetActiveProvider { handle:0 }
	);

	assert_eq!(
		DecodeOk(Wire::SCM_Set_Active_Provider, &[json!(7.5)]),

		Command::Enum::SCMSetActiveProvider { handle:0 }
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::SCM_Set_Active_Provider, &[json!("7")]),

		Err("Argument handle must be a number".to_string())
	);

	// --- themes: no arguments, extras ignored ---
	for (WireName, Expected) in [
		(Wire::Themes_Get_Active, Command::Enum::ThemesGetActive),

		(Wire::Themes_List, Command::Enum::ThemesList),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- workingCopy dirty reads / count: no arguments, extras ignored ---
	for (WireName, Expected) in [
		(
			Wire::Working_Copy_Get_All_Dirty,

			Command::Enum::WorkingCopyGetAllDirty,
		),

		(
			Wire::Working_Copy_Get_Dirty_Count,

			Command::Enum::WorkingCopyGetDirtyCount,
		),
	] {
		assert_eq!(DecodeOk(WireName, &[]), Expected);

		assert_eq!(DecodeOk(WireName, &[json!("ignored"), json!(7)]), Expected);
	}

	// --- workingCopy:isDirty: optional string URI; a missing URI reproduces
	// the handler's own error ---
	assert_eq!(
		DecodeOk(
			Wire::Working_Copy_Is_Dirty,

			&[json!("file:///tmp/land/a.rs")]
		),

		Command::Enum::WorkingCopyIsDirty {
			uri:"file:///tmp/land/a.rs".to_string(),
		}
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Working_Copy_Is_Dirty, &[]),

		Err("workingCopy:isDirty requires uri".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Working_Copy_Is_Dirty, &[json!(42)]),

		Err("Argument uri must be a string".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Working_Copy_Is_Dirty, &[json!(null)]),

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
			DecodeOk(Wire::Working_Copy_Set_Dirty, &Arguments),

			Command::Enum::WorkingCopySetDirty {
				uri:"file:///tmp/land/a.rs".to_string(),

				dirty:Dirty,
			}
		);
	}

	assert_eq!(
		Decode::Fn::Fn(Wire::Working_Copy_Set_Dirty, &[]),

		Err("workingCopy:setDirty requires uri".to_string())
	);

	assert_eq!(
		Decode::Fn::Fn(Wire::Working_Copy_Set_Dirty, &[json!(42)]),

		Err("Argument uri must be a string".to_string())
	);
}
