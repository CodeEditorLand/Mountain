//! # LibraryMountain::Binary::Host::DebugREPL::Test: pure protocol and form unit tests
//!
//! ## Contract
//!
//! - Exercises only pure code: `Request::Parse`/`Words`, `Reply` formatting,
//!   `Answer::Fn` for legacy forms and the handle-free structured forms
//!   (`help`, `gates`, `call`/`eval` usage errors, `ui`, `icons`), the
//!   `Alert::Build` option builder, `Eval::Script`, the alert ledger and the
//!   eval callback slots.
//! - `Every_Declared_Reactor_Feature_Is_Reported_By_Gates` reads Mountain's
//!   `Cargo.toml` at compile time and asserts the `gates` allow-list covers
//!   every declared `Reactor*` feature (in declaration order) and that
//!   `gates.compiled`, `Gates::Compiled` and `Gates::Names` agree for each.
//! - `MUST NOT` require a Tauri `AppHandle`, a window, a network listener or a
//!   cargo build of the application (mechanism: no call to `Install`, `Call`,
//!   `Alert::Fn`, `Eval::Fn` or any snapshot leaf that needs a handle).
//!
//! ## Limits
//!
//! - Compiled only under `#[cfg(test)]` with the `DebugREPL` feature; live
//!   dispatch (`call`/`alert`/`eval`/snapshots) is covered by the REPL smoke
//!   tests against a running debug build.

use serde_json::{Value, json};

use super::{
	Alerts,
	Answer,
	Callbacks,
	Config,
	Forms,
	HTTP,
	Outcome,
	Reply,
	Request,
	ResultCommand,
};

/// Parses the compact JSON payload of an `ok ` or `err ` reply.
fn Payload(Line:&str) -> Value {

	serde_json::from_str(
		Line.strip_prefix("ok ")
			.or_else(|| Line.strip_prefix("err "))
			.unwrap_or(""),
	)
	.unwrap_or(Value::Null)
}

/// Asserts the reply is one of the structured `ok <json>` / `err <json>` lines.
fn Structured(Line:&str) -> Value {

	assert!(
		Line.starts_with("ok ") || Line.starts_with("err "),

		"not a structured reply: {Line}"
	);

	let Value = Payload(Line);

	assert!(Value.is_object(), "reply payload is not a JSON object: {Line}");

	Value
}

/// Declared feature names in the `[features]` table of Mountain's manifest, in
/// declaration order.
fn DeclaredFeatures() -> Vec<String> {

	let Manifest = include_str!("../../../../../Cargo.toml");

	let mut InFeatures = false;

	let mut Names = Vec::new();

	for Line in Manifest.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') {
			InFeatures = Trimmed == "[features]";

			continue;
		}

		if !InFeatures || Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		if let Some((Name, _)) = Trimmed.split_once('=') {
			let Name = Name.trim();

			if !Name.is_empty() {
				Names.push(Name.to_string());
			}
		}
	}

	Names
}

#[test]
fn Legacy_Ping_And_Unknown_Form_Keep_Their_Wire_Shape() {

	assert_eq!(Answer::Fn("ping"), "ok pong");

	assert_eq!(Answer::Fn("ping   "), "ok pong");

	assert_eq!(Answer::Fn("bogus"), "refused: unknown form `bogus`");

	assert_eq!(Answer::Fn("source nope"), "refused: unknown source `nope`");

	assert_eq!(Answer::Fn("source both"), "ok source both");
}

#[test]
fn State_Line_Keeps_Legacy_Fields_And_Appends_Route_Features_Ready() {

	let Line = Answer::Fn("state");

	assert!(Line.starts_with("ok pid="), "unexpected state line: {Line}");

	assert!(Line.contains(" uptime_ms="));

	assert!(Line.contains(" watches="));

	assert!(Line.contains(" debugserver="));

	assert!(Line.contains(" route="));

	assert!(Line.contains(" features=DebugREPL"));

	assert!(Line.ends_with(" ready=false") || Line.ends_with(" ready=true"));

	assert!(!Line.contains('\n'));
}

#[test]
fn Log_Watch_And_Where_Never_Panic_On_Empty_Or_Odd_Input() {

	assert!(Answer::Fn("log").starts_with("ok "));

	assert!(Answer::Fn("log not-a-number").starts_with("ok "));

	assert!(Answer::Fn("watch").starts_with("ok "));

	assert!(Answer::Fn("where").starts_with("ok "));

	assert!(Answer::Fn("live ping").starts_with("ok live ok pong"));
}

#[test]
fn Malformed_JSON_Request_Becomes_A_Parse_Error_Reply() {

	let Line = Answer::Fn("{not json");

	assert!(Line.starts_with("err "), "unexpected reply: {Line}");

	assert_eq!(Payload(&Line)["kind"], "parse");

	assert_eq!(Payload(&Answer::Fn("{\"method\":\"x\"}"))["kind"], "usage");

	assert_eq!(Payload(&Answer::Fn("{\"form\":7}"))["kind"], "usage");

	assert_eq!(
		Answer::Fn("{\"form\":\"nope\"}"),

		"refused: unknown form `nope`"
	);
}

#[test]
fn Plain_Request_Splits_Form_Rest_And_Quote_Aware_Args() {

	let Parsed =
		Request::Parse("ALERT \"hello world\" --title \"Land \\\"App\\\"\"")
			.expect("plain request parses");

	assert_eq!(Parsed.Form, "alert");

	assert_eq!(Parsed.Rest, "\"hello world\" --title \"Land \\\"App\\\"\"");

	assert_eq!(
		Parsed.Args,

		vec![
			"hello world".to_string(),

			"--title".to_string(),

			"Land \"App\"".to_string(),
		]
	);

	assert!(Parsed.JSON.is_none());

	assert_eq!(
		Request::Words(r"C:\Temp\file --x"),

		vec![r"C:\Temp\file".to_string(), "--x".to_string()]
	);
}

#[test]
fn JSON_Request_Carries_Form_And_Fields() {

	let Parsed = Request::Parse("  {\"form\":\"CALL\",\"method\":\"nativeHost:getOSColorScheme\",\"params\":[1]}  ")
		.expect("JSON request parses");

	assert_eq!(Parsed.Form, "call");

	assert!(Parsed.Args.is_empty());

	assert_eq!(
		Parsed.JSON.expect("JSON request keeps its object")["method"],

		"nativeHost:getOSColorScheme"
	);
}

#[test]
fn Reply_Formatting_Is_Compact_Single_Line_JSON() {

	assert_eq!(Reply::Ok(json!({"a": 1})), "ok {\"a\":1}");

	let Error = Reply::Err(Reply::Failure::With(
		"timeout",

		"line one\nline two",

		"id",

		json!(7),
	));

	assert!(Error.starts_with("err "));

	assert!(!Error.contains('\n'), "reply must stay on one line");

	let Value = Payload(&Error);

	assert_eq!(Value["kind"], "timeout");

	assert_eq!(Value["error"], "line one\nline two");

	assert_eq!(Value["id"], 7);

	assert_eq!(Reply::Refused("unknown form `x`"), "refused: unknown form `x`");
}

#[test]
fn Help_Catalog_Lists_Every_Structured_Form() {

	let Line = Answer::Fn("help");

	assert!(Line.starts_with("ok "));

	let Value = Structured(&Line);

	let Forms:Vec<String> = Value["forms"]
		.as_array()
		.expect("forms array")
		.iter()
		.filter_map(|Each| Each["form"].as_str().map(str::to_string))
		.collect();

	for Name in [
		"ping",

		"state",

		"help",

		"call",

		"alert",

		"alerts",

		"last-alert",

		"eval",

		"ui",

		"gates",

		"availability",

		"app",

		"window",

		"workspace",

		"dto",

		"extensions",

		"icons",

		"config",

		"commands",
	] {
		assert!(Forms.iter().any(|Each| Each == Name), "help misses `{Name}`");
	}

	let One = Structured(&Answer::Fn("help call"));

	assert_eq!(One["form"], "call");

	assert!(One["usage"].as_str().unwrap_or("").starts_with("call <method>"));

	assert_eq!(Structured(&Answer::Fn("help features"))["form"], "gates");

	let Unknown = Answer::Fn("help nonsense");

	assert!(Unknown.starts_with("err "));

	assert_eq!(Payload(&Unknown)["kind"], "usage");
}

#[test]
fn Gates_Reports_Compiled_Features_And_Allow_Listed_Runtime_Flags() {

	let Value = Structured(&Answer::Fn("gates"));

	assert_eq!(Value["compiled"]["DebugREPL"], true);

	assert_eq!(Value["compiled"]["ResearchPreview"], true);

	assert!(Value["compiled"]["RouteWindow"].is_boolean());

	assert!(Value["build"]["pid"].is_u64());

	assert!(Value["runtime"].is_object());

	assert!(Value["runtime"].get("DebugREPL").is_some());

	assert!(Value["runtime"].get("CdpPort").is_some());

	assert!(Value["runtime"].get("LandRoute").is_some());

	// `features` is an alias of `gates`.
	assert_eq!(Answer::Fn("features"), Answer::Fn("gates"));
}

#[test]
fn Availability_Reports_Runtime_States_Fallbacks_And_Counts() {

	let Value = Structured(&Answer::Fn("availability"));

	assert_eq!(Value["schema"], "land.feature-availability/1");

	assert!(Value["profile"].is_object());

	assert!(Value["profile"]["name"].is_string());

	assert!(Value["profile"]["selected_by"].is_string());

	assert!(Value["features"].is_array());

	assert!(Value["capabilities"].is_array());

	assert!(Value["fallbacks"].is_array());

	assert!(Value["observed_fallbacks"].is_array());

	assert!(Value["warnings"].is_array());

	assert!(Value["counts"]["features"].is_u64());

	assert!(Value["counts"]["observed_fallbacks"].is_u64());

	// Every feature row carries the typed availability vocabulary.
	for Each in Value["features"].as_array().expect("features") {
		let State = Each["state"].as_str().expect("state string");

		assert!(
			Common::Domain::FeatureAvailability::Availability::Availability::Parse(
				State
			)
			.is_some(),

			"unknown availability state `{State}`"
		);
	}

	// `capabilities` is an alias of `availability`.
	assert_eq!(Answer::Fn("capabilities"), Answer::Fn("availability"));

	assert_eq!(
		Structured(&Answer::Fn("help availability"))["form"],

		"availability"
	);

	assert_eq!(
		Structured(&Answer::Fn("help capabilities"))["form"],

		"availability"
	);
}

#[test]
fn Every_Declared_Reactor_Feature_Is_Reported_By_Gates() {

	let AllDeclared = DeclaredFeatures();

	let Declared:Vec<String> = AllDeclared
		.iter()
		.filter(|Name| Name.starts_with("Reactor"))
		.cloned()
		.collect();

	// Guard against a vacuous pass if the manifest parse or section name
	// changes: the Reactor family is large and includes the wave-5 leaves.
	assert!(
		Declared.len() >= 42,

		"parsed too few Reactor* features: {Declared:?}"
	);

	for Required in [
		"ReactorBackend",

		"ReactorBuild",

		"ReactorExtensionState",

		"ReactorMainThread",

		"ReactorExtensionMetadata",

		"ReactorMementos",

		"ReactorDomainCommands",
	] {
		assert!(
			Declared.iter().any(|Each| Each == Required),

			"Cargo.toml no longer declares `{Required}`; update this test"
		);
	}

	let Reported = Forms::Gates::Features;

	for Name in &Declared {
		assert!(
			Reported.contains(&Name.as_str()),

			"Gates::Features misses declared feature `{Name}`"
		);
	}

	// Every Reactor* entry in the allow-list is a declared Cargo feature, in
	// Cargo.toml declaration order.
	let ReactorReported:Vec<&str> = Reported
		.iter()
		.copied()
		.filter(|Name| Name.starts_with("Reactor"))
		.collect();

	assert_eq!(
		ReactorReported,

		Declared.iter().map(String::as_str).collect::<Vec<_>>()
	);

	// Every reported feature (not just Reactor*) is declared, so the `cfg!`
	// checks stay quiet under `unexpected_cfgs`.
	for Name in Reported {
		assert!(
			AllDeclared.iter().any(|Each| Each == Name),

			"Gates::Features reports undeclared feature `{Name}`"
		);
	}

	// `gates.compiled` lists every Reactor* key with a boolean even when none
	// is compiled; `Compiled` and `Names()` agree with those booleans.
	let Value = Structured(&Answer::Fn("gates"));

	let Compiled = Value["compiled"].as_object().expect("compiled object");

	let Names = Forms::Gates::Names();

	let AnyReactor = Declared.iter().any(|Name| Forms::Gates::Compiled(Name));

	for Name in &Declared {
		let Each = Compiled
			.get(Name)
			.unwrap_or_else(|| panic!("gates.compiled misses `{Name}`"));

		let Flag = Each.as_bool().unwrap_or_else(|| {
			panic!("gates.compiled[`{Name}`] is not a boolean")
		});

		assert_eq!(
			Flag,

			Forms::Gates::Compiled(Name),

			"gates.compiled[`{Name}`] disagrees with Compiled"
		);

		assert_eq!(
			Flag,

			Names.iter().any(|Listed| *Listed == Name.as_str()),

			"Names() disagrees with gates.compiled[`{Name}`]"
		);

		if !AnyReactor {
			assert!(
				!Flag,

				"no Reactor* feature is compiled; `{Name}` must be false"
			);
		}
	}

	if !AnyReactor {
		assert!(
			Names.iter().all(|Name| !Name.starts_with("Reactor")),

			"no Reactor* feature is compiled; Names() must omit them"
		);
	}

	// `state`'s `features=` is `Names()` joined by commas.
	let StateLine = Answer::Fn("state");

	let FeaturesField = StateLine
		.split(" features=")
		.nth(1)
		.and_then(|Each| Each.split(" ready=").next())
		.unwrap_or("");

	let ListedInState:Vec<&str> = match FeaturesField.is_empty() {
		true => Vec::new(),

		false => FeaturesField.split(',').collect(),
	};

	assert_eq!(ListedInState, Names);
}

#[test]
fn Call_And_Eval_Refuse_Missing_Arguments_Before_Touching_Handles() {

	assert_eq!(Payload(&Answer::Fn("call"))["kind"], "usage");

	assert_eq!(
		Payload(&Answer::Fn("call nativeHost:getOSColorScheme {not-json"))["kind"],

		"parse"
	);

	assert_eq!(
		Payload(&Answer::Fn("{\"form\":\"call\",\"params\":[]}"))["kind"],

		"usage"
	);

	assert_eq!(Payload(&Answer::Fn("eval"))["kind"], "usage");

	assert_eq!(Payload(&Answer::Fn("{\"form\":\"eval\"}"))["kind"], "usage");
}

#[test]
fn UI_Usage_And_Handle_Readiness_Are_Reported_Without_A_Handle() {

	assert_eq!(Payload(&Answer::Fn("ui"))["kind"], "usage");

	assert_eq!(
		Payload(&Answer::Fn("{\"form\":\"ui\",\"args\":[]}"))["kind"],

		"usage"
	);

	assert_eq!(
		Payload(&Answer::Fn("ui workbench.action.showCommands {not-json"))["kind"],

		"parse"
	);

	// Valid usage with no attached AppHandle: both forms report not_ready
	// before any script is injected.
	let UI = Answer::Fn("ui workbench.action.showCommands");

	assert_eq!(Payload(&UI)["kind"], "not_ready");

	assert_eq!(Payload(&Answer::Fn("icons"))["kind"], "not_ready");

	assert_eq!(Payload(&Answer::Fn("commands workbench"))["kind"], "not_ready");

	assert_eq!(Payload(&Answer::Fn("commands registry"))["kind"], "not_ready");
}

#[test]
fn UI_Parses_Plain_And_JSON_Requests_And_Builds_The_Command_Script() {

	let Plain = Request::Parse(
		"ui workbench.action.openSettings [\"@id:editor.fontSize\"] --timeout 2500",
	)
	.expect("request parses");

	let (Command, Args, Timeout) = Forms::UI::Parse(&Plain).expect("ui parses");

	assert_eq!(Command, "workbench.action.openSettings");

	assert_eq!(Args, vec![json!("@id:editor.fontSize")]);

	assert_eq!(Timeout, 2500);

	let JSON = Request::Parse(
		"{\"form\":\"ui\",\"command\":\"workbench.action.foo\",\"args\":{\"a\":1},\"timeout_ms\":99}",
	)
	.expect("request parses");

	let (Command, Args, Timeout) = Forms::UI::Parse(&JSON).expect("ui parses");

	assert_eq!(Command, "workbench.action.foo");

	// A non-array args value is one positional argument.
	assert_eq!(Args, vec![json!({"a": 1})]);

	assert_eq!(Timeout, 99);

	let Script = Forms::UI::Script(
		"workbench.action.openSettings",

		&[json!("@id:editor.fontSize")],
	)
	.expect("script builds");

	// The build emits the compact OXC codegen form; the debug script is a
	// payload template and `Forms::UI::Script` only replaces its one
	// expression placeholder. Compare without insignificant whitespace.
	let Compact:String =
		Script.chars().filter(|Each| !Each.is_whitespace()).collect();

	assert!(Script.contains("__CEL_WORKBENCH__"));

	assert!(Script.contains("__CEL_SERVICES__"));

	assert!(Script.contains("executeCommand("));

	assert!(Script.contains("workbench.action.openSettings"));

	assert!(Script.contains("\"@id:editor.fontSize\""));

	assert!(Script.contains("await H.executeCommand("));

	assert!(Compact.contains("unavailable:true"));

	// The command result is serialised separately from the envelope so a
	// circular/BigInt result becomes serialized:false instead of an eval error.
	assert!(Script.contains("JSON.stringify(R)"));

	assert!(Compact.contains("serialized=false"));

	assert!(Script.contains("non-serializable result: "));

	assert!(Compact.contains("serialized:serialized,note:note"));

	assert!(!Script.contains('\n'));
}

#[test]
fn UI_ReplyOf_Reports_Non_Serializable_Results_As_Ok() {

	let Line = Forms::UI::ReplyOf(
		"workbench.action.openSettings",

		&json!({
			"note": "non-serializable result: TypeError: Converting circular structure to JSON",
			"ok": true,
			"result": null,
			"serialized": false,
			"via": "workbench",
		}),
	);

	assert!(Line.starts_with("ok "), "unexpected reply: {Line}");

	let Value = Payload(&Line);

	assert_eq!(Value["command"], "workbench.action.openSettings");

	assert_eq!(Value["via"], "workbench");

	assert!(Value["result"].is_null());

	assert_eq!(Value["serialized"], false);

	assert!(
		Value["note"]
			.as_str()
			.unwrap_or("")
			.contains("non-serializable result")
	);

	let Good = Payload(&Forms::UI::ReplyOf(
		"workbench.action.openSettings",

		&json!({
			"note": null,
			"ok": true,
			"result": {"a": 1},
			"serialized": true,
			"via": "services",
		}),
	));

	assert_eq!(Good["result"], json!({"a": 1}));

	assert_eq!(Good["serialized"], true);

	assert!(Good["note"].is_null());

	let Missing = Payload(&Forms::UI::ReplyOf(
		"x",

		&json!({
			"ok": false,
			"reason": "no workbench command service: ...",
			"unavailable": true,
		}),
	));

	assert_eq!(Missing["kind"], "unavailable");

	assert_eq!(Missing["command"], "x");

	assert!(
		Missing["error"].as_str().unwrap_or("").starts_with("unavailable: ")
	);
}

#[test]
fn Icons_Script_Collects_Font_Dom_And_Asset_Facts() {

	let Script = Forms::Snapshot::Icons::Script();

	assert!(Script.contains("document.fonts"));

	assert!(Script.contains("document.fonts.check(\"16px codicon\")"));

	assert!(Script.contains(".codicon"));

	assert!(Script.contains("getComputedStyle"));

	assert!(Script.contains("codicon.css"));

	assert!(Script.contains("codicon-modifiers.css"));

	assert!(Script.contains("getEntriesByType(\"resource\")"));

	assert!(Script.contains("try {"));
}

#[test]
fn Commands_Script_And_Names_Extraction() {

	let Script = Forms::Snapshot::Commands::Script();

	// Prefer the real workbench registry, then the other services.
	assert!(Script.contains("CommandRegistry"));

	assert!(Script.contains("Reg.getCommands()"));

	assert!(Script.contains("_commands"));

	assert!(Script.contains("command-registry"));

	assert!(Script.contains("__CEL_WORKBENCH__"));

	assert!(Script.contains("__CEL_SERVICES__"));

	assert!(Script.contains("getCommands(false)"));

	assert!(Script.contains("available: false"));

	assert_eq!(
		Forms::Snapshot::Commands::NamesOf(&json!({
			"available": true,
			"commands": ["b", "a", "b"],
		})),

		Some(vec!["a".to_string(), "b".to_string()])
	);

	assert_eq!(
		Forms::Snapshot::Commands::NamesOf(&json!({
			"available": true,
			"commands": [{"id": "x"}, "y"],
		})),

		Some(vec!["x".to_string(), "y".to_string()])
	);

	// `[id, value]` pairs and `{key}` entries are accepted too.
	assert_eq!(
		Forms::Snapshot::Commands::NamesOf(&json!({
			"available": true,
			"commands": [["b", {}], ["a", {}], "c"],
		})),

		Some(vec!["a".to_string(), "b".to_string(), "c".to_string()])
	);

	assert_eq!(
		Forms::Snapshot::Commands::NamesOf(&json!({
			"available": true,
			"commands": [{"key": "k"}, {"id": "i"}],
		})),

		Some(vec!["i".to_string(), "k".to_string()])
	);

	assert_eq!(
		Forms::Snapshot::Commands::NamesOf(
			&json!({"available": false, "reason": "none"})
		),

		None
	);

	assert_eq!(
		Forms::Snapshot::Commands::NamesOf(&json!({"available": true})),

		None
	);

	assert_eq!(Forms::Snapshot::Commands::NamesOf(&json!(7)), None);
}

#[test]
fn Documents_Script_Reads_Models_Editor_Groups_And_Active_Editor() {

	let Script = Forms::Snapshot::Documents::Script();

	assert!(Script.contains("Models.getModels()"));

	assert!(Script.contains("getLanguageId"));

	assert!(Script.contains("getLineCount"));

	assert!(Script.contains("EditorGroups"));

	assert!(Script.contains("activeGroup"));

	assert!(Script.contains("CodeEditorService"));

	assert!(Script.contains("getActiveCodeEditor"));

	assert!(Script.contains("listCodeEditors"));

	assert!(Script.contains("available: false"));
}

#[test]
fn Documents_Live_URIs_Prefer_Models_Then_Editor_Groups() {

	let FromModels = Forms::Snapshot::Documents::Live {
		Available:true,

		Via:Some("models".to_string()),

		Models:vec![
			json!({"uri": "file:///b.ts", "language": "typescript", "line_count": 10, "version": 2}),

			json!({"uri": "file:///a.ts", "language": "typescript", "line_count": 3, "version": 1}),

			json!({"uri": "file:///b.ts"}),
		],

		Editors:vec!["file:///ignored.ts".to_string()],

		Active:Some("file:///a.ts".to_string()),

		Groups:Some(1),

		Reason:None,
	};

	assert_eq!(
		FromModels.URIs(),

		vec!["file:///a.ts".to_string(), "file:///b.ts".to_string()]
	);

	assert_eq!(
		FromModels
			.Model("file:///b.ts")
			.and_then(|Each| Each.get("line_count"))
			.and_then(Value::as_u64),

		Some(10)
	);

	assert!(FromModels.Model("file:///missing.ts").is_none());

	assert_eq!(
		Forms::Snapshot::Documents::Live {
			Available:true,

			Via:Some("editor-groups".to_string()),

			Models:vec![],

			Editors:vec![
				"file:///x.ts".to_string(),
				"file:///y.ts".to_string()
			],

			Active:None,

			Groups:Some(2),

			Reason:None,
		}
		.URIs(),

		vec!["file:///x.ts".to_string(), "file:///y.ts".to_string()]
	);
}

#[test]
fn Workspace_Settings_Parse_Is_Plain_JSON_Only() {

	let Parsed = Forms::Snapshot::Configuration::ParseSettings(
		"{\"editor.fontSize\": 14, \"files.exclude\": {\"**/target\": true}}",
	)
	.expect("plain JSON settings parse");

	assert_eq!(Parsed["editor.fontSize"], 14);

	assert_eq!(Parsed["files.exclude"]["**/target"], true);

	assert!(
		Forms::Snapshot::Configuration::ParseSettings("[1, 2]")
			.expect_err("an array is not a settings object")
			.contains("not a JSON object")
	);

	assert!(
		Forms::Snapshot::Configuration::ParseSettings(
			"{\n // comment\n \"editor.tabSize\": 4\n}",
		)
		.expect_err("JSONC comments are not plain JSON")
		.contains("not plain JSON")
	);
}

#[test]
fn Outcome_Decodes_Success_And_Error_Envelopes_From_Both_Transports() {

	assert_eq!(
		Outcome::Decode(&json!({"ok": true, "value": 5, "undefined": false})),

		Ok((json!(5), false))
	);

	assert_eq!(
		Outcome::Decode(&json!({"ok": true, "undefined": true})),

		Ok((Value::Null, true))
	);

	assert_eq!(
		Outcome::Decode(&json!({"ok": false, "error": "Error: boom"})),

		Err("Error: boom".to_string())
	);

	assert!(Outcome::Decode(&json!({"ok": false})).is_err());

	assert!(Outcome::Decode(&json!(7)).is_err());
}

#[test]
fn Result_Command_Completes_A_Pending_Callback_Slot() {

	let ID = Callbacks::Register();

	assert_eq!(
		ResultCommand::DebugREPLResult(
			ID,

			json!({"ok": true, "undefined": false, "value": "relayed"}),
		),

		Ok(json!({"accepted": true}))
	);

	assert_eq!(Callbacks::Wait(ID, 100), Some(Ok((json!("relayed"), false))));

	let Failed = Callbacks::Register();

	ResultCommand::DebugREPLResult(
		Failed,

		json!({"error": "js failed", "ok": false}),
	)
	.expect("command accepts the error envelope");

	assert_eq!(
		Callbacks::Wait(Failed, 100),

		Some(Err("js failed".to_string()))
	);

	// An unknown id is accepted and ignored: no panic, no slot created.
	assert_eq!(
		ResultCommand::DebugREPLResult(
			u64::MAX - 7,

			json!({"ok": true, "value": 1})
		),

		Ok(json!({"accepted": true}))
	);
}

#[test]
fn Alert_Build_Turns_Plain_Flags_Into_ShowMessageBox_Options() {

	let Request = Request::Parse(
		"alert \"Build finished\" --title Land --type warning --detail \"3 warnings\" --wait --timeout 250",
	)
	.expect("request parses");

	let Built = Forms::Alert::Build(&Request).expect("options build");

	assert_eq!(Built.Message, "Build finished");

	assert_eq!(Built.Title, "Land");

	assert_eq!(Built.Kind, "warning");

	assert!(Built.Wait);

	assert_eq!(Built.Timeout, 250);

	assert_eq!(Built.Value["message"], "Build finished");

	assert_eq!(Built.Value["title"], "Land");

	assert_eq!(Built.Value["type"], "warning");

	assert_eq!(Built.Value["detail"], "3 warnings");
}

#[test]
fn Alert_Build_Applies_Handler_Fallbacks_And_JSON_Buttons() {

	let Empty = Request::Parse("alert").expect("request parses");

	let Fallback = Forms::Alert::Build(&Empty).expect("options build");

	assert_eq!(Fallback.Message, Forms::Alert::FallbackMessage);

	assert_eq!(Fallback.Title, Forms::Alert::FallbackTitle);

	assert!(Fallback.Value.get("message").is_none());

	assert_eq!(Fallback.Value["type"], "info");

	assert_eq!(
		Forms::Alert::Build(
			&Request::Parse("alert --detail \"Only detail\"")
				.expect("request parses")
		)
		.expect("options build")
		.Message,

		"Only detail"
	);

	let JSON = Request::Parse(
		"{\"form\":\"alert\",\"message\":\"Save?\",\"title\":\"Land\",\"type\":\"error\",\"buttons\":[\"Save\",\"Cancel\"],\"cancelId\":1,\"wait\":true,\"timeout_ms\":99}",
	)
	.expect("request parses");

	let Built = Forms::Alert::Build(&JSON).expect("options build");

	assert_eq!(Built.Kind, "error");

	assert_eq!(Built.Value["buttons"], json!(["Save", "Cancel"]));

	assert_eq!(Built.Value["cancelId"], 1);

	assert!(Built.Wait);

	assert_eq!(Built.Timeout, 99);
}

#[test]
fn Eval_Script_Embeds_The_Js_Literal_And_Callback_URL() {

	let Script = Forms::Eval::Script(
		42,

		5051,

		"await Promise.resolve(\"hi\\n\"); 1 + 1",
	)
	.expect("script builds");

	let Compact:String =
		Script.chars().filter(|Each| !Each.is_whitespace()).collect();

	assert!(Compact.contains("__LAND_BIND__.__LAND_ID__"));

	assert!(Compact.contains("__LAND_BIND__.__LAND_URL__"));

	assert!(Script.contains("\"__LAND_ID__\":42"));

	assert!(Script.contains("http://127.0.0.1:5051/__repl__/result/"));

	assert!(Script.contains("await compile("));

	assert!(Compact.contains("__LAND_BIND__.__LAND_JS__"));

	assert!(Compact.contains("(asyncfunction(){}).constructor"));

	assert!(Script.contains("await Promise.resolve(\\\"hi\\\\n\\\"); 1 + 1"));

	// CSP-safe relay first, localhost fetch fallback second.
	assert!(Script.contains("__TAURI_INTERNALS__"));

	assert!(Script.contains("__LAND_HOST__"));

	assert!(Script.contains("\"DebugREPLResult\""));

	assert!(Script.contains("fetchSend"));

	assert!(Script.contains("result is not JSON-serializable"));

	assert!(!Script.contains('\n'));

	assert!(!Script.contains("__LAND_BIND_PAYLOAD__"));
}

#[test]
fn Alert_Ledger_Records_Pending_Then_Answered_Outcomes() {

	let ID = Alerts::Begin("ledger test".into(), "Land".into(), "info".into());

	let Pending = Alerts::Find(ID).expect("record exists");

	assert_eq!(Pending.Status, "pending");

	assert_eq!(Pending.Message, "ledger test");

	assert!(Pending.Response.is_none());

	Alerts::Finish(ID, Ok(json!({"response": 0})));

	let Answered = Alerts::Wait(ID, 10).expect("record still in ledger");

	assert_eq!(Answered.Status, "answered");

	assert_eq!(Answered.Response, Some(0));

	assert_eq!(Answered.JSON()["status"], "answered");

	assert_eq!(Alerts::Last().map(|Each| Each.ID), Some(ID));

	let FailedID =
		Alerts::Begin("ledger failure".into(), "Land".into(), "error".into());

	Alerts::Finish(FailedID, Err("dialog join error".into()));

	let Failed = Alerts::Find(FailedID).expect("record exists");

	assert_eq!(Failed.Status, "failed");

	assert_eq!(Failed.Error.as_deref(), Some("dialog join error"));

	assert!(Alerts::List().len() <= Alerts::Capacity);

	assert_eq!(
		Structured(&Answer::Fn("last-alert"))["alert"]["id"],

		json!(FailedID)
	);
}

#[test]
fn Eval_Callbacks_Complete_Or_Time_Out_Without_Panicking() {

	let ID = Callbacks::Register();

	assert_eq!(Callbacks::Wait(ID, 5), None);

	Callbacks::Complete(ID, Ok((json!(5), false)));

	// A late callback after the timeout is ignored.
	Callbacks::Complete(ID, Ok((json!(6), false)));

	let Late = Callbacks::Register();

	Callbacks::Complete(Late, Ok((json!("done"), false)));

	assert_eq!(Callbacks::Wait(Late, 100), Some(Ok((json!("done"), false))));

	let Failed = Callbacks::Register();

	Callbacks::Complete(Failed, Err("boom".into()));

	assert_eq!(Callbacks::Wait(Failed, 100), Some(Err("boom".into())));

	let Cancelled = Callbacks::Register();

	Callbacks::Cancel(Cancelled);

	assert_eq!(Callbacks::Wait(Cancelled, 5), None);
}

#[test]
fn HTTP_Detects_Callback_Requests_Only() {

	assert!(HTTP::Is("POST /__repl__/result/1 HTTP/1.1"));

	assert!(HTTP::Is("OPTIONS /__repl__/result/1 HTTP/1.1"));

	assert!(HTTP::Is("GET / HTTP/1.1"));

	assert!(!HTTP::Is("ping"));

	assert!(!HTTP::Is("call nativeHost:getOSColorScheme"));

	assert!(!HTTP::Is("eval POST /x"));
}

#[test]
fn Bound_Port_Is_A_Once_Record() {

	// No other test binds the listener, so the slot starts empty and the first
	// Set wins.
	let First = Config::BoundPort::Get();

	if First.is_none() {
		Config::BoundPort::Set(5051);

		assert_eq!(Config::BoundPort::Get(), Some(5051));

		Config::BoundPort::Set(6000);

		assert_eq!(Config::BoundPort::Get(), Some(5051));
	} else {
		Config::BoundPort::Set(6000);

		assert_eq!(Config::BoundPort::Get(), First);
	}
}

#[test]
fn Effect_Ledger_Form_Reports_The_Ledger_Snapshot() {

	let Line = Answer::Fn("effects");

	assert!(Line.starts_with("ok "), "effects form: {Line}");

	let Snapshot = Payload(&Line);

	assert_eq!(Snapshot["schema"], "land.effect-ledger/1");

	assert!(Snapshot["entries"].is_array());

	assert!(Snapshot["counters"].is_array());

	assert!(Snapshot["duplicates"].is_array());

	assert!(Snapshot["capacity"].as_u64().is_some());

	let Alias = Answer::Fn("effect-ledger");

	assert!(Alias.starts_with("ok "), "effect-ledger form: {Alias}");
}
