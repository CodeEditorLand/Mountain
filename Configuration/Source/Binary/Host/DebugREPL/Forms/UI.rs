//! # LibraryMountain::Binary::Host::DebugREPL::Forms::UI: workbench command bridge
//!
//! ## Contract
//!
//! - `Parse(<Request>) -> Result<(String, Vec<Value>, u64), Failure>`: accepts
//!   `ui <command> [args-json] [--timeout <ms>]` or `{"form":"ui","command":
//!   "<id>","args":[...],"timeout_ms":N}`. An args array spreads into
//!   positional command arguments, any other JSON value is one argument, and
//!   omitted args pass none. Pure: no handle, no I/O.
//! - `Script(<Command>, <Args>) -> Result<String, Failure>`: builds the JS
//!   expression that resolves the live workbench command service and awaits
//!   `executeCommand(<command>, ...<args>)`: `globalThis.__CEL_WORKBENCH__.
//!   commands.executeCommand` first, then `globalThis.__CEL_SERVICES__.
//!   Commands.executeCommand` (the same hosts Sky's command-catalog smoke test
//!   resolves). The command result is JSON-stringified separately from the
//!   envelope, so a circular / BigInt / function result never breaks the reply:
//!   it becomes `result:null, serialized:false, note:"non-serializable result:
//!   ..."` while the command itself still counts as succeeded. Pure.
//! - `ReplyOf(<Command>, <Envelope>) -> String`: maps the eval envelope to the
//!   `ui` wire reply. Pure.
//! - `Fn(<Request>) -> String`: runs `Script` through `Forms::Eval::Run` with a
//!   bounded wait (default `DefaultTimeout` = 15000 ms) and answers `ok
//!   {"command","via":"workbench"|"services","result":<json>,"serialized":
//!   <bool>,"note":<string|null>}`. `serialized` is `false` with `result:null`
//!   and a `note` when the command returned `undefined`, a function/symbol, or
//!   a value that JSON cannot represent (for example a workbench service object
//!   with circular references).
//! - Refuses a missing command (`usage`) and invalid args JSON (`parse`) before
//!   touching any handle.
//! - When the page exposes no command service it returns an `unavailable`
//!   envelope and the reply is `err {"error":"unavailable: ...","kind":
//!   "unavailable","command":"..."}`. A command that throws or rejects maps to
//!   `err {"kind":"command_error","error":"...","command":"..."}`; `not_ready`,
//!   `unavailable` (no WebView window), `timeout` and `eval_error` pass through
//!   from `Eval::Run`.
//!
//! ## Limits
//!
//! - The command runs in the renderer with its normal UI side effects; a
//!   command that opens a modal picker blocks this client connection until it
//!   resolves or the timeout fires. A non-serialisable result is not
//!   summarised: `result` is `null` and `note` carries the engine's message.
//! - A workbench that has not booted yet (no `__CEL_SERVICES__` /
//!   `__CEL_WORKBENCH__`) answers `unavailable`; retry after the workbench is
//!   interactive.

/// Default bounded wait for one command, in milliseconds, from the authored
/// `DebugREPL.UI` operation class.
pub const DefaultTimeout:u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds("DebugREPL.UI");

/// Parses a `ui` request into `(command, args, timeout_ms)`.
pub fn Parse(
	Request:&Request::DebugREPLRequestRow,
) -> Result<(String, Vec<Value>, u64), Failure> {

	match &Request.JSON {
		Some(JSON) => {
			let Timeout = JSON
				.get("timeout_ms")
				.and_then(Value::as_u64)
				.unwrap_or(DefaultTimeout);

			Ok((
				match JSON.get("command").and_then(Value::as_str) {
					Some(Each) if !Each.trim().is_empty() => {
						Each.trim().to_string()
					},

					_ => {
						return Err(Failure::New(
							"usage",

							"usage: ui <command> [args-json]  |  {\"form\":\"ui\",\
					 \"command\":\"<id>\",\"args\":[...],\"timeout_ms\":15000}",
						));
					},
				},

				match JSON.get("args") {
					Some(Value::Array(Items)) => Items.clone(),

					Some(Value::Null) | None => Vec::new(),

					Some(Other) => vec![Other.clone()],
				},

				Timeout,
			))
		},

		None => {
			let mut Rest = Request.Rest.trim().to_string();

			let mut Timeout = DefaultTimeout;

			if let Some((Head, Tail)) = Rest.rsplit_once("--timeout") {
				if let Ok(Parsed) = Tail.trim().parse::<u64>() {
					Timeout = Parsed;

					Rest = Head.trim_end().to_string();
				}
			}

			let (Command, Remainder) =
				match Rest.split_once(char::is_whitespace) {
					Some((Command, Remainder)) => {
						(Command.trim(), Remainder.trim())
					},

					None => (Rest.trim(), ""),
				};

			if Command.is_empty() {
				return Err(Failure::New(
					"usage",

					"usage: ui <command> [args-json] [--timeout <ms>]",
				));
			}

			Ok((
				Command.to_string(),

				if Remainder.is_empty() {
					Vec::new()
				} else {
					match serde_json::from_str::<Value>(Remainder) {
						Ok(Value::Array(Items)) => Items,

						Ok(Other) => vec![Other],

						Err(Error) => {
							return Err(Failure::New(
								"parse",

								format!("invalid args JSON: {Error}"),
							));
						},
					}
				},

				Timeout,
			))
		},
	}
}

/// Builds the JS expression that runs one workbench command.
pub fn Script(Command:&str, Args:&[Value]) -> Result<String, Failure> {

	let Payload = serde_json::json!({
		"__LAND_ARGS__": Args,
		"__LAND_COMMAND__": Command,
	});

	Ok(Script!("Binary/Host/DebugREPL/Forms/UI")
		.replace("__LAND_BIND_PAYLOAD__", &Payload.to_string()))
}

/// Maps one eval envelope from `Script` to the `ui` wire reply.
pub fn ReplyOf(Command:&str, Payload:&Value) -> String {

	if Payload.get("ok").and_then(Value::as_bool) == Some(true) {
		Reply::Ok(json!({
			"command": Command,
			"note": Payload.get("note").cloned().unwrap_or(Value::Null),
			"result": Payload.get("result").cloned().unwrap_or(Value::Null),
			"serialized": Payload.get("serialized").and_then(Value::as_bool).unwrap_or(true),
			"via": Payload.get("via").cloned().unwrap_or(Value::Null),
		}))
	} else if Payload.get("unavailable").and_then(Value::as_bool) == Some(true)

	{
		Reply::Err(Failure::With(
			"unavailable",

			format!(
				"unavailable: {}",

				Payload
					.get("reason")
					.and_then(Value::as_str)
					.unwrap_or("no workbench command service is exposed")
			),

			"command",

			json!(Command),
		))
	} else {
		Reply::Err(Failure::With(
			"dispatch",

			format!("unexpected ui bridge result: {Payload}"),

			"command",

			json!(Command),
		))
	}
}

/// Runs one workbench command in the live WebView and returns its result.
pub fn Fn(Request:&Request::DebugREPLRequestRow) -> String {

	let (Command, Args, Timeout) = match Parse(Request) {
		Ok(Each) => Each,

		Err(Problem) => return Reply::Err(Problem),
	};

	let Script = match Script(&Command, &Args) {
		Ok(Each) => Each,

		Err(Problem) => return Reply::Err(Problem),
	};

	match super::Eval::Run(&Script, Timeout) {
		Ok((_, Payload, _)) => ReplyOf(&Command, &Payload),

		Err(Problem) if Problem.kind == "eval_error" => {
			Reply::Err(Failure::With(
				"command_error",

				Problem.message,

				"command",

				json!(Command),
			))
		},

		Err(Problem) => Reply::Err(Problem),
	}
}

use serde_json::{Value, json};

use super::super::{Reply, Reply::Failure, Request};
