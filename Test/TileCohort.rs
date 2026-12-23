//! # LibraryMountain::Test::TileCohort: first tile cohort tests (Phase 1)
//!
//! ## Contract
//!
//! - `GetConfiguration_Resolves_Key_Or_Refuses`: proves `getConfiguration`
//!   returns the read instruction for `[key]`, `{"key": key}` and `{"0": key}`
//!   and refuses a missing key and a non-string key with the Mountain errors.
//! - `ExecuteCommand_Resolves_Id_Args_And_Fallback`: proves `executeCommand`
//!   parses `{"command","args"}`, `{"commandId","arguments"}` and `[id, args]`
//!   and emits the Cocoon fallback
//!   (`ExtHostCommands.ExecuteContributedCommand`, 30 s).
//! - `ShowInformationMessage_Resolves_Message_And_Items`: proves
//!   `showInformationMessage` returns the `info` message instruction with items
//!   or `null` and a `success: true`.
//! - `MainThreadCommandsExecuteCommand_Resolves_Through_Generated_Dispatch`:
//!   proves the RPC tile classifies the surface through
//!   `RPC::Dispatch::Resolve_Method` to a `Handler` with a dispatch row.
//! - `Tiles_Implement_Surface_Contract_And_Name_Evidence`: proves every tile
//!   implements `Surface` with its exact identity and non-empty `EVIDENCE`.
//! - `ShowWarningAndErrorMessages_Resolve_Severity_And_Items`: proves the
//!   warning/error message tiles return their severity instructions and refuse
//!   non-JSON arguments.
//! - `GetCommands_Resolves_Provider_Instruction`: proves `getCommands` returns
//!   the list instruction and ignores arguments.
//! - `ApplyEditAndSaveAll_Relay_Editor_Events`: proves `applyEdit` and
//!   `saveAll` return their `sky://editor/*` relay events with normalized
//!   payloads.
//! - `NewAppInstall_Resolves_False`: proves the `env.isNewAppInstall` tile
//!   returns `false` for any JSON arguments, refuses non-JSON arguments, and
//!   carries its exact surface identity; also proves the documented distinction
//!   from `InitData.environment.isNewAppInstall`, whose shared storage-marker
//!   helper is `true` for a fresh profile and `false` once
//!   `User/globalStorage/storage.json` exists, and that `telemetryInfo` uses
//!   the fixed 2024-01-01 `firstSessionDate` seed.
//! - `Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native`:
//!   proves the override table is sorted, marks `onDid*`/`onWill*`/`register*`
//!   surfaces `Discard`, marks the manual-tile instruction surfaces `Native`,
//!   marks the manual-tile relay surfaces and the Cocoon-relayed surfaces
//!   `Relay`, and carries no `Passthrough` rows.
//!
//! ## Limits
//!
//! - Pure decision tests: no runtime, provider, Tauri handle or Vine client is
//!   constructed.
//! - Requires `Water_Generated`; compiled out of the default feature set.

#![cfg(feature = "Water_Generated")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use serde_json::{Value, json};
use LibraryMountain::{
	ExtHostRPC::MainThreadCommandsShape::executeCommand as RPC_Tile,
	Generated::Index::Contract::Surface,
	Tile::{
		applyEdit as ApplyEdit_Tile,
		getCommands as GetCommands_Tile,
		saveAll as SaveAll_Tile,
		showErrorMessage as Error_Tile,
		showWarningMessage as Warning_Tile,
	},
	VSCodeAPI::{
		commands::executeCommand as Command_Tile,
		env::isNewAppInstall as NewInstall_Tile,
		window::showInformationMessage as Info_Tile,
		workspace::getConfiguration as Config_Tile,
	},
};

#[path = "../Configuration/Override/Water/Surfaces.rs"]
mod OverrideSurfaces;

fn Parsed(Text:&str) -> Value {
	serde_json::from_str(Text).expect("JSON output")
}

#[test]
fn GetConfiguration_Resolves_Key_Or_Refuses() {
	let Expected = json!({
		"key":"editor.fontSize",
		"overrides":{},
		"provider":Config_Tile::PROVIDER,
	});

	assert_eq!(
		Parsed(&Config_Tile::Resolve(r#"["editor.fontSize"]"#).expect("array")),
		Expected
	);

	assert_eq!(
		Parsed(
			&Config_Tile::Resolve(r#"{"key":"editor.fontSize"}"#)
				.expect("object key")
		),
		Expected
	);

	assert_eq!(
		Parsed(
			&Config_Tile::Resolve(r#"{"0":"editor.fontSize"}"#)
				.expect("object index")
		),
		Expected
	);

	assert_eq!(
		Parsed(&Config_Tile::Resolve(r#"[]"#).expect("whole configuration")),
		json!({
			"provider":Config_Tile::PROVIDER,
			"key":Value::Null,
			"overrides":{},
		})
	);

	assert_eq!(
		Parsed(&Config_Tile::Resolve(r#"{}"#).expect("empty object")),
		json!({
			"provider":Config_Tile::PROVIDER,
			"key":Value::Null,
			"overrides":{},
		})
	);

	assert_eq!(
		Config_Tile::Resolve(r#"[42]"#).expect_err("non-string key"),
		"Configuration key must be a string"
	);

	assert!(
		Config_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Config_Tile::Tile::SURFACE,
		"VSCodeAPI/workspace/getConfiguration"
	);

	assert!(!Config_Tile::EVIDENCE.is_empty());
}

#[test]
fn ExecuteCommand_Resolves_Id_Args_And_Fallback() {
	let Expected = json!({
		"args":{"path":"a.ts"},
		"command":"workbench.action.files.save",
		"fallback":{
			"method":Command_Tile::FALLBACK_METHOD,
			"params":["workbench.action.files.save", {"path":"a.ts"}],
			"target":Command_Tile::FALLBACK_TARGET,
			"timeoutMs":Command_Tile::FALLBACK_TIMEOUT_MS,
		},
		"provider":Command_Tile::PROVIDER,
	});

	assert_eq!(
		Parsed(
			&Command_Tile::Resolve(
				r#"{"command":"workbench.action.files.save","args":{"path":"a.ts"}}"#
			)
			.expect("object command")
		),
		Expected
	);

	assert_eq!(
		Parsed(
			&Command_Tile::Resolve(
				r#"{"commandId":"workbench.action.files.save","arguments":{"path":"a.ts"}}"#
			)
			.expect("object commandId")
		),
		Expected
	);

	assert_eq!(
		Parsed(
			&Command_Tile::Resolve(
				r#"["workbench.action.files.save", {"path":"a.ts"}]"#
			)
			.expect("array")
		),
		Expected
	);

	assert!(
		Command_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Command_Tile::Tile::SURFACE,
		"VSCodeAPI/commands/executeCommand"
	);

	assert!(!Command_Tile::EVIDENCE.is_empty());
}

#[test]
fn ShowInformationMessage_Resolves_Message_And_Items() {
	let Expected = json!({
		"items":["Open", "Close"],
		"message":"Saved",
		"provider":Info_Tile::PROVIDER,
		"severity":Info_Tile::SEVERITY,
		"success":true,
	});

	assert_eq!(
		Parsed(
			&Info_Tile::Resolve(r#"["Saved", "Open", "Close"]"#)
				.expect("array")
		),
		Expected
	);

	assert_eq!(
		Parsed(
			&Info_Tile::Resolve(
				r#"{"message":"Saved","items":["Open","Close"]}"#
			)
			.expect("object")
		),
		Expected
	);

	assert_eq!(
		Parsed(&Info_Tile::Resolve(r#"["Saved"]"#).expect("no items")),
		json!({
			"provider":Info_Tile::PROVIDER,
			"severity":"info",
			"message":"Saved",
			"items":Value::Null,
			"success":true,
		})
	);

	assert_eq!(
		Parsed(&Info_Tile::Resolve(r#"[]"#).expect("empty message")),
		json!({
			"provider":Info_Tile::PROVIDER,
			"severity":"info",
			"message":"",
			"items":Value::Null,
			"success":true,
		})
	);

	assert!(
		Info_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Info_Tile::Tile::SURFACE,
		"VSCodeAPI/window/showInformationMessage"
	);

	assert!(!Info_Tile::EVIDENCE.is_empty());
}

#[test]
fn MainThreadCommandsExecuteCommand_Resolves_Through_Generated_Dispatch() {
	let Body = Parsed(&RPC_Tile::Resolve(r#"[]"#).expect("resolve"));

	assert_eq!(Body["outcome"], json!("Handler"));

	assert_eq!(
		Body["surface"],
		json!("ExtHostRPC/MainThreadCommandsShape/$executeCommand")
	);

	assert_eq!(
		Body["handlerSurface"],
		json!("ExtHostRPC/MainThreadCommandsShape")
	);

	assert_eq!(Body["shape"], json!("MainThreadCommandsShape"));

	assert_eq!(Body["method"], json!("$executeCommand"));

	assert_eq!(Body["dispatch"], json!(true));

	assert_eq!(
		Body["dispatchSurface"],
		json!("ExtHostRPC/MainThreadCommandsShape/$executeCommand")
	);

	assert_eq!(Body["provider"], json!("Passthrough"));

	assert!(
		RPC_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		RPC_Tile::Tile::SURFACE,
		"ExtHostRPC/MainThreadCommandsShape/$executeCommand"
	);

	assert_eq!(
		RPC_Tile::Tile::TILE,
		"Mountain/ExtHostRPC/MainThreadCommandsShape/$executeCommand"
	);

	assert!(!RPC_Tile::EVIDENCE.is_empty());
}

#[test]
fn Manual_Tile_Registry_Dispatches_Before_Generated_And_Unknown_Is_None() {
	let Tiles = LibraryMountain::Tile::TILES;

	assert_eq!(Tiles.len(), 51);

	let mut Sorted = Tiles.to_vec();

	Sorted.sort_unstable();

	assert_eq!(Sorted, Tiles.to_vec(), "TILES must be sorted");

	for Surface in Tiles {
		assert!(LibraryMountain::Tile::Known(Surface), "{Surface}");

		assert!(
			!LibraryMountain::Tile::Handle(Surface, r#"["x"]"#)
				.expect("manual tile")
				.expect("tile result")
				.is_empty(),
			"{Surface}"
		);
	}

	assert!(
		LibraryMountain::Tile::Handle("VSCodeAPI/unknown/x", "[]").is_none()
	);

	let Out =
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"VSCodeAPI/workspace/openTextDocument",
			r#"["file:///a.ts"]"#,
		)
		.expect("manual tile dispatched");

	assert!(Out.contains("sky://window/showTextDocument"), "{Out}");
}

#[test]
fn RPC_Family_Tile_Serves_Any_Shape_Method_Surface() {
	let Body = Parsed(
		&LibraryMountain::Tile::Handle(
			"ExtHostRPC/MainThreadWorkspaceShape/$checkExists",
			r#"["file:///a.ts"]"#,
		)
		.expect("family tile")
		.expect("family result"),
	);

	assert_eq!(Body["outcome"], json!("Handler"));

	assert_eq!(
		Body["surface"],
		json!("ExtHostRPC/MainThreadWorkspaceShape/$checkExists")
	);

	assert_eq!(
		Body["handlerSurface"],
		json!("ExtHostRPC/MainThreadWorkspaceShape")
	);

	assert_eq!(Body["shape"], json!("MainThreadWorkspaceShape"));

	assert_eq!(Body["method"], json!("$checkExists"));

	let Missing = Parsed(
		&LibraryMountain::Tile::Handle(
			"ExtHostRPC/MainThreadWorkspaceShape/$missing",
			"[]",
		)
		.expect("family tile")
		.expect("family result"),
	);

	assert_eq!(Missing["outcome"], json!("Discard"));

	assert_eq!(Missing["reason"], json!("Unknown_Method"));

	let Gap = Parsed(
		&LibraryMountain::Tile::Handle(
			"ExtHostRPC/MainThreadThemingShape/$anything",
			"[]",
		)
		.expect("family tile")
		.expect("family result"),
	);

	assert_eq!(Gap["outcome"], json!("Gap"));

	assert_eq!(Gap["shape"], json!("MainThreadThemingShape"));

	let Unknown = Parsed(
		&LibraryMountain::Tile::Handle("ExtHostRPC/NotAShape", "[]")
			.expect("rpc family")
			.expect("rpc result"),
	);

	assert_eq!(Unknown["outcome"], json!("Discard"));

	assert_eq!(Unknown["reason"], json!("Unknown_Surface"));

	assert!(
		LibraryMountain::Tile::Handle("VSCodeAPI/unknown/x", "[]").is_none()
	);

	let Error = LibraryMountain::Tile::Handle(
		"ExtHostRPC/MainThreadWorkspaceShape/$checkExists",
		"not json",
	)
	.expect("family tile")
	.expect_err("invalid args must refuse");

	assert!(Error.starts_with("Invalid_Args:"), "{Error}");
}

#[test]
fn RPC_Family_Tile_Serves_Shape_Level_Surfaces() {
	let Body = Parsed(
		&LibraryMountain::Tile::Handle(
			"ExtHostRPC/MainThreadCommandsShape",
			"[]",
		)
		.expect("rpc family")
		.expect("rpc result"),
	);

	assert_eq!(Body["outcome"], json!("Handler"));

	assert_eq!(Body["surface"], json!("ExtHostRPC/MainThreadCommandsShape"));

	assert_eq!(
		Body["handlerSurface"],
		json!("ExtHostRPC/MainThreadCommandsShape")
	);

	assert_eq!(Body["shape"], json!("MainThreadCommandsShape"));

	assert_eq!(Body["provider"], json!("Passthrough"));

	let Gap = Parsed(
		&LibraryMountain::Tile::Handle(
			"ExtHostRPC/MainThreadThemingShape",
			"[]",
		)
		.expect("rpc family")
		.expect("rpc result"),
	);

	assert_eq!(Gap["outcome"], json!("Gap"));

	assert_eq!(Gap["shape"], json!("MainThreadThemingShape"));
}

#[test]
fn Relay_Tile_Serves_Passthrough_Rows_And_Leaves_Owned_Rows_Alone() {
	let Body = Parsed(
		&LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"Node/fs",
			r#"[{"a":1}]"#,
		)
		.expect("relay fallback"),
	);

	assert_eq!(Body["provider"], json!("Cocoon"));

	assert_eq!(Body["via"], json!("Vine"));

	assert_eq!(Body["target"], json!("cocoon-main"));

	assert_eq!(Body["surface"], json!("Node/fs"));

	assert_eq!(Body["args"], json!([{ "a":1 }]));

	let Applied = Parsed(
		&LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"VSCodeAPI/workspace/applyEdit",
			r#"[{"uri":"file:///a.ts","edits":[{"newText":"x"}]}]"#,
		)
		.expect("manual tile"),
	);

	assert_eq!(Applied["event"], json!("sky://editor/applyEdits"));

	assert_eq!(Applied["payload"]["uri"], json!("file:///a.ts"));

	let Node = Parsed(
		&LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"Node/fs",
			"[]",
		)
		.expect("relay fallback"),
	);

	assert_eq!(Node["surface"], json!("Node/fs"));

	assert_eq!(Node["provider"], json!("Cocoon"));

	assert!(
		LibraryMountain::Relay::Handle("VSCodeAPI/debug/addBreakpoints", "[]")
			.is_none()
	);

	let Handler = LibraryMountain::Generated::Index::Surfaces::NATIVE
		.iter()
		.find(|Item| Item.Surface == "VSCodeAPI/debug/addBreakpoints")
		.expect("native handler");

	assert_eq!(
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			Handler.Surface,
			Handler.Args,
		)
		.expect("native replay"),
		Handler.Result,
		"native replay must keep precedence over Relay"
	);

	let Error =
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"Node/fs", "not json",
		)
		.expect_err("invalid args must refuse");

	assert!(Error.starts_with("Invalid_Args:"), "{Error}");

	let Unknown =
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"VSCodeAPI/unknown/x",
			"[]",
		)
		.expect_err("unknown surface must refuse");

	assert!(Unknown.starts_with("Unknown_Surface:"), "{Unknown}");

	assert!(!LibraryMountain::Relay::EVIDENCE.is_empty());
}

#[test]
fn Tile_Evidence_Rows_Resolve_To_Real_Files_And_Lines() {
	let Root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

	for Surface in LibraryMountain::Tile::TILES {
		assert!(
			!LibraryMountain::Tile::Evidence_Of(Surface).is_empty(),
			"{Surface}"
		);
	}

	assert!(
		LibraryMountain::Tile::Evidence_Of("VSCodeAPI/unknown/x").is_empty()
	);

	let Errors = LibraryMountain::Tile::Evidence_Errors(Root);

	assert!(Errors.is_empty(), "{Errors:?}");
}

#[test]
fn Every_Generated_Surface_Has_An_Owner() {
	let mut Count = 0usize;

	for Row in LibraryMountain::Generated::Index::Surfaces::SURFACES {
		assert!(
			(LibraryMountain::Tile::Known(Row.Surface)
				|| Row
					.Surface
					.starts_with(LibraryMountain::RPC::Family::PREFIX)
				|| LibraryMountain::Relay::Handle(Row.Surface, "[]").is_some())
				|| Row.Provider == "Native",
			"{} ({}) has no tile owner",
			Row.Surface,
			Row.Provider
		);

		if let Err(Error) = LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			Row.Surface,
			"[]",
		) {
			assert!(
				!Error.starts_with("Passthrough:"),
				"{} still answers Passthrough: {Error}",
				Row.Surface
			);
		}

		Count += 1;
	}

	assert_eq!(Count, 402, "generated surface rows");
}

#[test]
fn Tile_Dispatch_Is_The_Runtime_Boundary() {
	assert_eq!(
		LibraryMountain::Tile::Dispatch(
			"VSCodeAPI/workspace/openTextDocument",
			r#"["file:///a.ts"]"#
		)
		.expect("dispatch"),
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"VSCodeAPI/workspace/openTextDocument",
			r#"["file:///a.ts"]"#,
		)
		.expect("registry")
	);

	let Relay = Parsed(
		&LibraryMountain::Tile::Dispatch("Node/fs", "[]")
			.expect("relay fallback"),
	);

	assert_eq!(Relay["provider"], json!("Cocoon"));

	assert_eq!(Relay["surface"], json!("Node/fs"));

	let Applied = Parsed(
		&LibraryMountain::Tile::Dispatch(
			"VSCodeAPI/workspace/applyEdit",
			r#"[{"uri":"file:///a.ts","edits":[]}]"#,
		)
		.expect("manual tile"),
	);

	assert_eq!(Applied["event"], json!("sky://editor/applyEdits"));
}

#[test]
fn ShowWarningAndErrorMessages_Resolve_Severity_And_Items() {
	let ExpectedWarning = json!({
		"items":["Retry", "Cancel"],
		"message":"Unsaved changes",
		"provider":Warning_Tile::PROVIDER,
		"severity":Warning_Tile::SEVERITY,
		"success":true,
	});

	assert_eq!(
		Parsed(
			&Warning_Tile::Resolve(r#"["Unsaved changes", "Retry", "Cancel"]"#)
				.expect("warning array")
		),
		ExpectedWarning
	);

	assert_eq!(
		Parsed(
			&Warning_Tile::Resolve(
				r#"{"message":"Unsaved changes","items":["Retry","Cancel"]}"#
			)
			.expect("warning object")
		),
		ExpectedWarning
	);

	assert_eq!(Warning_Tile::SEVERITY, "warning");

	assert_eq!(
		Parsed(&Error_Tile::Resolve(r#"["Boom"]"#).expect("error array")),
		json!({
			"items":Value::Null,
			"message":"Boom",
			"provider":Error_Tile::PROVIDER,
			"severity":"error",
			"success":true,
		})
	);

	assert_eq!(Error_Tile::SEVERITY, "error");

	assert!(
		Warning_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert!(
		Error_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		Warning_Tile::Tile::SURFACE,
		"VSCodeAPI/window/showWarningMessage"
	);

	assert_eq!(Error_Tile::Tile::SURFACE, "VSCodeAPI/window/showErrorMessage");

	assert!(!Warning_Tile::EVIDENCE.is_empty());

	assert!(!Error_Tile::EVIDENCE.is_empty());
}

#[test]
fn GetCommands_Resolves_Provider_Instruction() {
	assert_eq!(
		Parsed(&GetCommands_Tile::Resolve("[]").expect("get commands")),
		json!({ "provider":GetCommands_Tile::PROVIDER })
	);

	assert_eq!(
		Parsed(
			&GetCommands_Tile::Resolve(r#"["ignored"]"#)
				.expect("get commands ignores args")
		),
		json!({ "provider":GetCommands_Tile::PROVIDER })
	);

	assert!(
		GetCommands_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(
		GetCommands_Tile::Tile::SURFACE,
		"VSCodeAPI/commands/getCommands"
	);

	assert!(!GetCommands_Tile::EVIDENCE.is_empty());
}

#[test]
fn ApplyEditAndSaveAll_Relay_Editor_Events() {
	let Applied = Parsed(
		&ApplyEdit_Tile::Relay(
			r#"[{"uri":"file:///a.ts","edits":[{"newText":"x"}]}]"#,
		)
		.expect("apply edit"),
	);

	assert_eq!(Applied["event"], json!("sky://editor/applyEdits"));

	assert_eq!(Applied["payload"]["uri"], json!("file:///a.ts"));

	assert_eq!(Applied["payload"]["edits"], json!([{ "newText":"x" }]));

	assert_eq!(
		Parsed(&ApplyEdit_Tile::Relay("[]").expect("empty apply edit"))["payload"],
		json!({ "edits":[], "uri":"" })
	);

	assert_eq!(
		Parsed(
			&ApplyEdit_Tile::Relay(
				r#"[{"uri":{"value":"file:///b.ts"},"edits":[]}]"#
			)
			.expect("nested uri")
		)["payload"]["uri"],
		json!("file:///b.ts")
	);

	let Saved = Parsed(
		&SaveAll_Tile::Relay(r#"{"includeUntitled":true}"#).expect("save all"),
	);

	assert_eq!(Saved["event"], json!("sky://editor/saveAll"));

	assert_eq!(Saved["payload"], json!({ "includeUntitled":true }));

	assert_eq!(
		Parsed(&SaveAll_Tile::Relay("[]").expect("save all default"))["payload"],
		json!({ "includeUntitled":false })
	);

	assert_eq!(
		Parsed(&SaveAll_Tile::Relay(r#"[true]"#).expect("save all positional"))
			["payload"],
		json!({ "includeUntitled":true })
	);

	assert!(
		ApplyEdit_Tile::Relay("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert!(
		SaveAll_Tile::Relay("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(ApplyEdit_Tile::Tile::SURFACE, "VSCodeAPI/workspace/applyEdit");

	assert_eq!(SaveAll_Tile::Tile::SURFACE, "VSCodeAPI/workspace/saveAll");
}

#[test]
fn NewAppInstall_Resolves_False() {
	assert_eq!(NewInstall_Tile::Resolve("[]").expect("empty args"), "false");

	assert_eq!(NewInstall_Tile::Resolve("{}").expect("object args"), "false");

	assert!(
		NewInstall_Tile::Resolve("not json")
			.expect_err("invalid")
			.starts_with("Invalid_Args:")
	);

	assert_eq!(NewInstall_Tile::TILE, "Mountain/VSCodeAPI/env/isNewAppInstall");

	assert_eq!(NewInstall_Tile::SURFACE, "VSCodeAPI/env/isNewAppInstall");

	assert_eq!(NewInstall_Tile::Tile::SURFACE, "VSCodeAPI/env/isNewAppInstall");

	// The tile mirrors the extension API value derived from the fixed
	// `telemetryInfo.firstSessionDate` seed, not the separate dynamic
	// `environment.isNewAppInstall` init-data field.
	assert_eq!(
		LibraryMountain::ProcessManagement::InitializationData::FirstSessionDate,
		"2024-01-01T00:00:00.000Z"
	);

	let Root = std::env::temp_dir()
		.join(format!("mountain-new-install-cohort-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("temp root");

	assert!(
		LibraryMountain::ProcessManagement::InitializationData::IsNewAppInstallAt(
			&Root
		),
		"environment.isNewAppInstall is true for a fresh profile"
	);

	let Marker =
		LibraryMountain::ProcessManagement::InitializationData::NewInstallMarker(
			&Root,
		);

	std::fs::create_dir_all(Marker.parent().expect("marker parent"))
		.expect("marker dir");

	std::fs::write(&Marker, "{}").expect("marker write");

	assert!(
		!LibraryMountain::ProcessManagement::InitializationData::IsNewAppInstallAt(
			&Root
		),
		"environment.isNewAppInstall turns false once storage.json exists"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Authored_Overrides_Classify_Notifications_As_Discard_And_Tiles_As_Native() {
	let Rows = OverrideSurfaces::SURFACES;

	assert_eq!(Rows.len(), 195, "override row count");

	let mut Previous:Option<&str> = None;

	for Row in Rows {
		assert!(
			Previous.map_or(true, |Prev| Prev < Row.Surface),
			"override rows sorted at {}",
			Row.Surface
		);

		Previous = Some(Row.Surface);

		assert_eq!(Row.State, "Override", "state for {}", Row.Surface);

		assert_eq!(
			Row.Tile,
			format!("Mountain/{}", Row.Surface),
			"tile for {}",
			Row.Surface
		);

		assert_eq!(Row.Match, "exact", "match for {}", Row.Surface);

		assert!(
			matches!(Row.Provider, "Discard" | "Native" | "Relay"),
			"provider for {} is {}",
			Row.Surface,
			Row.Provider
		);
	}

	for Surface in [
		"VSCodeAPI/authentication/onDidChangeSessions",
		"VSCodeAPI/commands/registerCommand",
		"VSCodeAPI/languages/registerDefinitionProvider",
		"VSCodeAPI/languages/registerHoverProvider",
		"VSCodeAPI/tasks/onDidStartTask",
		"VSCodeAPI/window/onDidChangeActiveTextEditor",
		"VSCodeAPI/workspace/onWillSaveTextDocument",
	] {
		let Row = Rows
			.iter()
			.find(|Row| Row.Surface == Surface)
			.unwrap_or_else(|| panic!("missing override row for {Surface}"));

		assert_eq!(Row.Provider, "Discard", "provider for {Surface}");
	}

	for Surface in [
		"VSCodeAPI/commands/executeCommand",
		"VSCodeAPI/commands/getCommands",
		"VSCodeAPI/env/isNewAppInstall",
		"VSCodeAPI/window/showErrorMessage",
		"VSCodeAPI/window/showInformationMessage",
		"VSCodeAPI/window/showWarningMessage",
	] {
		let Row = Rows
			.iter()
			.find(|Row| Row.Surface == Surface)
			.unwrap_or_else(|| panic!("missing override row for {Surface}"));

		assert_eq!(Row.Provider, "Native", "provider for {Surface}");

		assert!(
			LibraryMountain::Tile::Known(Surface),
			"manual tile for {Surface}"
		);
	}

	for Surface in [
		"VSCodeAPI/workspace/applyEdit",
		"VSCodeAPI/workspace/openTextDocument",
		"VSCodeAPI/workspace/saveAll",
	] {
		let Row = Rows
			.iter()
			.find(|Row| Row.Surface == Surface)
			.unwrap_or_else(|| panic!("missing override row for {Surface}"));

		assert_eq!(Row.Provider, "Relay", "provider for {Surface}");

		assert!(
			LibraryMountain::Tile::Known(Surface),
			"manual tile for {Surface}"
		);
	}

	assert_eq!(
		Rows.iter().filter(|Row| Row.Provider == "Discard").count(),
		108
	);

	assert_eq!(Rows.iter().filter(|Row| Row.Provider == "Native").count(), 46);

	assert_eq!(Rows.iter().filter(|Row| Row.Provider == "Relay").count(), 41);

	assert_eq!(
		Rows.iter().filter(|Row| Row.Provider == "Passthrough").count(),
		0
	);

	#[cfg(feature = "Water_Override")]
	assert_eq!(
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"VSCodeAPI/languages/registerHoverProvider",

			"[]",
		)
		.expect("discard"),

		"",

		"Discard override must acknowledge without relaying"
	);

	#[cfg(feature = "Water_Override")]
	assert!(
		LibraryMountain::Environment::LanguageFeatureProvider::ProviderLookup::Handle(
			"VSCodeAPI/workspace/applyEdit",

			r#"[{"uri":"file:///a.ts","edits":[]}]"#,
		)
		.expect("manual tile")
		.contains("sky://editor/applyEdits"),

		"manual tile must win over the override table"
	);
}

#[test]
fn Tile_Path_Scheme_Round_Trips_Manual_Files() {
	let Errors = LibraryMountain::Tile::Path_Errors(std::path::Path::new(
		env!("CARGO_MANIFEST_DIR"),
	));

	assert!(Errors.is_empty(), "{Errors:?}");
}
