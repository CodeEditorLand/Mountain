//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Commands: `commands` live workbench command list
//!
//! ## Contract
//!
//! - `Script() -> &'static str`: JS expression evaluated in the live WebView
//!   that enumerates the real workbench commands: it resolves the command
//!   host (`globalThis.__CEL_WORKBENCH__.commands.getCommands` first, then
//!   `globalThis.__CEL_SERVICES__.Commands.getCommands`), awaits
//!   `getCommands(false)` and returns `{available, via, count, commands}` or
//!   `{available:false, reason}`. Pure: no handle, no I/O in Rust.
//! - `NamesOf(<Value>) -> Option<Vec<String>>`: extracts the command ids from
//!   that result (strings or `{id}` objects), sorted and de-duplicated; `None`
//!   when the service was unavailable or the shape is wrong. Pure.
//! - `Fn(<Request>) -> String`: default `auto` mode asks the workbench first:
//!   `ok {"source":"workbench","via":"workbench"|"services","count":N,
//!   "commands":[id,...]}`. When the page exposes no command service, or the
//!   eval fails (not_ready/timeout/unavailable/eval_error), it falls back to
//!   Mountain's `ApplicationState.Extension.Registry.GetCommands()`:
//!   `ok {"source":"registry","count":N,"commands":[name,...],
//!   "fallback_reason":"..."}`. JSON `{"form":"commands","source":"registry"}`
//!   skips eval; `"source":"workbench"` disables the fallback;
//!   `"timeout_ms":N` bounds the eval (default `DefaultTimeout` = 5000 ms).
//!   A plain first word (`commands registry`, `commands workbench`) sets the
//!   same mode.
//! - Refuses with `err` when the requested source is unavailable and no
//!   fallback applies (mechanism: explicit `match` arms).
//!
//! ## Limits
//!
//! - Workbench ids come from the renderer's command service at call time; an
//!   empty list before the workbench boots is real data, not an error.
//! - The registry fallback lists Mountain's registered command names, not the
//!   renderer's command palette.

/// Default bounded wait for the workbench enumeration, in milliseconds.
pub const DefaultTimeout:u64 = 5000;

/// The WebView expression that enumerates the workbench command service.
pub fn Script() -> &'static str {
	r#"(async () => {
  var W = globalThis.__CEL_WORKBENCH__;
  var S = globalThis.__CEL_SERVICES__;
  var H = null;
  var via = null;
  if (W && W.commands && typeof W.commands.getCommands === "function") { H = W.commands; via = "workbench"; }
  else if (S && S.Commands && typeof S.Commands.getCommands === "function") { H = S.Commands; via = "services"; }
  if (!H) { return { available: false, reason: "no workbench command service exposing getCommands() (neither __CEL_WORKBENCH__.commands nor __CEL_SERVICES__.Commands)" }; }
  var list = await H.getCommands(false);
  var arr = [];
  if (list && typeof list[Symbol.iterator] === "function") {
    for (var x of list) { arr.push(typeof x === "string" ? x : String(x && x.id || x)); }
  }
  return { available: true, via: via, count: arr.length, commands: arr };
})()"#
}

/// Extracts sorted, de-duplicated command ids from a workbench result.
pub fn NamesOf(Value:&Value) -> Option<Vec<String>> {
	if Value.get("available").and_then(Value::as_bool) != Some(true) {
		return None;
	}

	let Items = Value.get("commands")?.as_array()?;

	let mut Names:Vec<String> = Items
		.iter()
		.filter_map(|Each| match Each {
			Value::String(Text) => Some(Text.clone()),

			Other => Other.get("id").and_then(Value::as_str).map(str::to_string),
		})
		.collect();

	Names.sort();

	Names.dedup();

	Some(Names)
}

/// The sorted command names registered in Mountain's `ExtensionRegistry`.
fn Registry() -> Result<Vec<String>, Failure> {
	let State = super::StateOf()?;

	let mut Names:Vec<String> =
		State.Extension.Registry.GetCommands().keys().cloned().collect();

	Names.sort();

	Ok(Names)
}

/// Answers the `commands` form: workbench commands when reachable, else the
/// Mountain registry.
pub fn Fn(Request:&Request::Struct) -> String {
	let Mode = match &Request.Json {
		Some(Json) => Json
			.get("source")
			.and_then(Value::as_str)
			.unwrap_or("auto")
			.to_string(),

		None => Request
			.Args
			.first()
			.cloned()
			.unwrap_or_else(|| String::from("auto")),
	}
	.to_lowercase();

	let Timeout = Request
		.Json
		.as_ref()
		.and_then(|Json| Json.get("timeout_ms").and_then(Value::as_u64))
		.unwrap_or(DefaultTimeout);

	if Mode == "registry" {
		return match Registry() {
			Ok(Names) => Reply::Ok(json!({
				"source": "registry",
				"count": Names.len(),
				"commands": Names,
			})),

			Err(Problem) => Reply::Err(Problem),
		};
	}

	match super::super::Eval::Run(Script(), Timeout) {
		Ok((_, Payload, _)) => {
			if let Some(Names) = NamesOf(&Payload) {
				return Reply::Ok(json!({
					"source": "workbench",
					"via": Payload.get("via").cloned().unwrap_or(Value::Null),
					"count": Names.len(),
					"commands": Names,
				}));
			}

			let Reason = Payload
				.get("reason")
				.and_then(Value::as_str)
				.unwrap_or("workbench command service did not expose getCommands()")
				.to_string();

			if Mode == "workbench" {
				return Reply::Err(Failure::New(
					"unavailable",
					format!("unavailable: {Reason}"),
				));
			}

			match Registry() {
				Ok(Names) => Reply::Ok(json!({
					"source": "registry",
					"count": Names.len(),
					"commands": Names,
					"fallback_reason": Reason,
				})),

				Err(Problem) => Reply::Err(Problem),
			}
		},

		Err(Problem) => {
			if Mode == "workbench" {
				return Reply::Err(Problem);
			}

			match Registry() {
				Ok(Names) => Reply::Ok(json!({
					"source": "registry",
					"count": Names.len(),
					"commands": Names,
					"fallback_reason": format!("{}: {}", Problem.kind, Problem.message),
				})),

				Err(Fallback) => Reply::Err(Fallback),
			}
		},
	}
}

use serde_json::{Value, json};

use super::super::super::Reply::{self, Failure};

use super::super::super::Request;
