//! # LibraryMountain::Binary::Host::DebugREPL::Test: pure protocol and form unit tests
//!
//! ## Contract
//!
//! - Exercises only pure code: `Request::Parse`/`Words`, `Reply` formatting,
//!   `Answer::Fn` for legacy forms and the handle-free structured forms
//!   (`help`, `gates`, `call`/`eval` usage errors, `ui`, `icons`), the
//!   `Alert::Build` option builder, `Eval::Script`, the alert ledger and the
//!   eval callback slots.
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

use super::{Alerts, Answer, Callbacks, Config, Forms, Http, Reply, Request};

/// Parses the compact JSON payload of an `ok ` or `err ` reply.
fn Payload(Line:&str) -> Value {
	let Text = Line
		.strip_prefix("ok ")
		.or_else(|| Line.strip_prefix("err "))
		.unwrap_or("");

	serde_json::from_str(Text).unwrap_or(Value::Null)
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

#[test]
fn Legacy_Ping_And_Unknown_Form_Keep_Their_Wire_Shape() {
	assert_eq!(Answer::Fn("ping"), "ok pong");

	assert_eq!(Answer::Fn("ping   "), "ok pong");

	assert_eq!(Answer::Fn("bogus"), "refused: unknown form `bogus`");

	assert_eq!(
		Answer::Fn("source nope"),
		"refused: unknown source `nope`"
	);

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
fn Malformed_Json_Request_Becomes_A_Parse_Error_Reply() {
	let Line = Answer::Fn("{not json");

	assert!(Line.starts_with("err "), "unexpected reply: {Line}");

	assert_eq!(Payload(&Line)["kind"], "parse");

	let Missing = Answer::Fn("{\"method\":\"x\"}");

	assert_eq!(Payload(&Missing)["kind"], "usage");

	let NonString = Answer::Fn("{\"form\":7}");

	assert_eq!(Payload(&NonString)["kind"], "usage");

	let Unknown = Answer::Fn("{\"form\":\"nope\"}");

	assert_eq!(Unknown, "refused: unknown form `nope`");
}

#[test]
fn Plain_Request_Splits_Form_Rest_And_Quote_Aware_Args() {
	let Parsed = Request::Parse("ALERT \"hello world\" --title \"Land \\\"App\\\"\"").expect("plain request parses");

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

	assert!(Parsed.Json.is_none());

	let Backslashes = Request::Words(r"C:\Temp\file --x");

	assert_eq!(
		Backslashes,
		vec![r"C:\Temp\file".to_string(), "--x".to_string()]
	);
}

#[test]
fn Json_Request_Carries_Form_And_Fields() {
	let Parsed = Request::Parse("  {\"form\":\"CALL\",\"method\":\"nativeHost:getOSColorScheme\",\"params\":[1]}  ")
		.expect("JSON request parses");

	assert_eq!(Parsed.Form, "call");

	assert!(Parsed.Args.is_empty());

	let Json = Parsed.Json.expect("JSON request keeps its object");

	assert_eq!(Json["method"], "nativeHost:getOSColorScheme");
}

#[test]
fn Reply_Formatting_Is_Compact_Single_Line_Json() {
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
		"ping", "state", "help", "call", "alert", "alerts", "last-alert", "eval",
		"ui", "gates", "app", "window", "workspace", "dto", "extensions", "icons",
		"config", "commands",
	] {
		assert!(Forms.iter().any(|Each| Each == Name), "help misses `{Name}`");
	}

	let One = Structured(&Answer::Fn("help call"));

	assert_eq!(One["form"], "call");

	assert!(One["usage"].as_str().unwrap_or("").starts_with("call <method>"));

	let Alias = Structured(&Answer::Fn("help features"));

	assert_eq!(Alias["form"], "gates");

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
fn Call_And_Eval_Refuse_Missing_Arguments_Before_Touching_Handles() {
	let NoMethod = Answer::Fn("call");

	assert_eq!(Payload(&NoMethod)["kind"], "usage");

	let BadParams = Answer::Fn("call nativeHost:getOSColorScheme {not-json");

	assert_eq!(Payload(&BadParams)["kind"], "parse");

	let JsonMissing = Answer::Fn("{\"form\":\"call\",\"params\":[]}");

	assert_eq!(Payload(&JsonMissing)["kind"], "usage");

	let NoJs = Answer::Fn("eval");

	assert_eq!(Payload(&NoJs)["kind"], "usage");

	let JsonNoJs = Answer::Fn("{\"form\":\"eval\"}");

	assert_eq!(Payload(&JsonNoJs)["kind"], "usage");
}

#[test]
fn Ui_And_Icons_Are_Explicit_Unavailable_Errors() {
	let Ui = Answer::Fn("ui workbench.action.showCommands");

	assert_eq!(Payload(&Ui)["kind"], "unavailable");

	assert!(Payload(&Ui)["error"].as_str().unwrap_or("").starts_with("unavailable: "));

	let Icons = Answer::Fn("icons");

	assert_eq!(Payload(&Icons)["kind"], "unavailable");

	assert!(Payload(&Icons)["error"].as_str().unwrap_or("").starts_with("unavailable: "));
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
fn Alert_Build_Applies_Handler_Fallbacks_And_Json_Buttons() {
	let Empty = Request::Parse("alert").expect("request parses");

	let Fallback = Forms::Alert::Build(&Empty).expect("options build");

	assert_eq!(Fallback.Message, Forms::Alert::FallbackMessage);

	assert_eq!(Fallback.Title, Forms::Alert::FallbackTitle);

	assert!(Fallback.Value.get("message").is_none());

	assert_eq!(Fallback.Value["type"], "info");

	let DetailOnly = Request::Parse("alert --detail \"Only detail\"").expect("request parses");

	let FromDetail = Forms::Alert::Build(&DetailOnly).expect("options build");

	assert_eq!(FromDetail.Message, "Only detail");

	let Json = Request::Parse(
		"{\"form\":\"alert\",\"message\":\"Save?\",\"title\":\"Land\",\"type\":\"error\",\"buttons\":[\"Save\",\"Cancel\"],\"cancelId\":1,\"wait\":true,\"timeout_ms\":99}",
	)
	.expect("request parses");

	let Built = Forms::Alert::Build(&Json).expect("options build");

	assert_eq!(Built.Kind, "error");

	assert_eq!(Built.Value["buttons"], json!(["Save", "Cancel"]));

	assert_eq!(Built.Value["cancelId"], 1);

	assert!(Built.Wait);

	assert_eq!(Built.Timeout, 99);
}

#[test]
fn Eval_Script_Embeds_The_Js_Literal_And_Callback_Url() {
	let Script = Forms::Eval::Script(42, 5051, "await Promise.resolve(\"hi\\n\"); 1 + 1")
		.expect("script builds");

	assert!(Script.contains("var id=42;"));

	assert!(Script.contains("http://127.0.0.1:5051/__repl__/result/"));

	assert!(Script.contains("await eval("));

	assert!(Script.contains("await Promise.resolve(\\\"hi\\\\n\\\"); 1 + 1"));

	assert!(Script.contains("JSON.stringify({ok:true,"));

	assert!(Script.contains("JSON.stringify({ok:false,"));

	assert!(!Script.contains('\n'));
}

#[test]
fn Alert_Ledger_Records_Pending_Then_Answered_Outcomes() {
	let Id = Alerts::Begin("ledger test".into(), "Land".into(), "info".into());

	let Pending = Alerts::Find(Id).expect("record exists");

	assert_eq!(Pending.Status, "pending");

	assert_eq!(Pending.Message, "ledger test");

	assert!(Pending.Response.is_none());

	Alerts::Finish(Id, Ok(json!({"response": 0})));

	let Answered = Alerts::Wait(Id, 10).expect("record still in ledger");

	assert_eq!(Answered.Status, "answered");

	assert_eq!(Answered.Response, Some(0));

	assert_eq!(Answered.Json()["status"], "answered");

	assert_eq!(Alerts::Last().map(|Each| Each.Id), Some(Id));

	let FailedId = Alerts::Begin("ledger failure".into(), "Land".into(), "error".into());

	Alerts::Finish(FailedId, Err("dialog join error".into()));

	let Failed = Alerts::Find(FailedId).expect("record exists");

	assert_eq!(Failed.Status, "failed");

	assert_eq!(Failed.Error.as_deref(), Some("dialog join error"));

	assert!(Alerts::List().len() <= Alerts::Capacity);

	assert_eq!(
		Structured(&Answer::Fn("last-alert"))["alert"]["id"],
		json!(FailedId)
	);
}

#[test]
fn Eval_Callbacks_Complete_Or_Time_Out_Without_Panicking() {
	let Id = Callbacks::Register();

	assert_eq!(Callbacks::Wait(Id, 5), None);

	Callbacks::Complete(Id, Ok((json!(5), false)));

	// A late callback after the timeout is ignored.
	Callbacks::Complete(Id, Ok((json!(6), false)));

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
fn Http_Detects_Callback_Requests_Only() {
	assert!(Http::Is("POST /__repl__/result/1 HTTP/1.1"));

	assert!(Http::Is("OPTIONS /__repl__/result/1 HTTP/1.1"));

	assert!(Http::Is("GET / HTTP/1.1"));

	assert!(!Http::Is("ping"));

	assert!(!Http::Is("call nativeHost:getOSColorScheme"));

	assert!(!Http::Is("eval POST /x"));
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
