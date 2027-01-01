//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Eval: evaluate JS in the live WebView
//!
//! ## Contract
//!
//! - `Script(<ID>, <Port>, <Js>) -> Result<String, Failure>`: builds the
//!   script injected into the WebView. It compiles `<Js>` with the async
//!   function constructor (`(async function(){}).constructor`): the
//!   expression form `return (<Js>\n);` is tried first, so expressions
//!   (including top-level `await`) yield their awaited value; if that does
//!   not parse, `<Js>` runs as an async function body (statements, `await`
//!   allowed, an explicit `return` produces the value). The awaited result is
//!   shipped as `{ok, value, undefined}` or `{ok:false, error}` back to Rust.
//!   Transport order: (1) the CSP-safe Tauri relay command `DebugREPLResult`
//!   through `globalThis.__TAURI_INTERNALS__.invoke("DebugREPLResult", {id,
//!   payload})`, or `globalThis.__LAND_HOST__.Invoke` when the Tauri internal
//!   is absent; (2) on absence or rejection of the relay, the localhost HTTP
//!   callback `POST http://127.0.0.1:<Port>/__repl__/result/<ID>`. Pure: no
//!   handle, no I/O.
//! - `Run(<Js>, <Millis>) -> Result<(u64, Value, bool), Failure>`: registers a
//!   callback slot, injects the script into the `main` window (or the first
//!   WebView window) and waits for the page's result; returns `(id, value,
//!   undefined)`. Internal callers (`ui`, `icons`, `commands`) use this.
//! - `Fn(<Request>) -> String`: accepts `eval <js> [--timeout <ms>]` or
//!   `{"form":"eval","js":"...","timeout_ms":N,"wait":true}`; success is `ok
//!   {"id","value","undefined"}`, `wait:false` is `ok {"id",
//!   "dispatched":true}`. Failures: `err {"kind":"eval_error","id"}` for a JS
//!   throw or unserialisable result, `err {"kind":"timeout","id"}` when no
//!   callback arrives, `err {"kind":"not_ready"|"unavailable"|"dispatch"}`.
//! - Refuses empty JS with `usage` before touching any handle (mechanism: the
//!   parse arm returns a `Failure`).
//!
//! ## Limits
//!
//! - Tauri's `eval` is fire-and-forget; the result only returns through the
//!   relay command (needs the `DebugREPLResult` registration in
//!   `Entry/Window/Build.rs`, feature-gated `DebugREPL`) or the localhost
//!   fetch (needs `http://127.0.0.1:*` in the page's `connect-src`). A page
//!   that exposes neither (stock VS Code workbench CSP with the relay not
//!   registered) runs the JS but surfaces `err {"kind":"timeout"}`.
//! - V8 rejects `await` inside direct `eval` even when the eval sits in an
//!   async function, so `<Js>` is compiled with the async function constructor
//!   instead; that requires `script-src 'unsafe-eval'` (present in both the
//!   bundled Land workbench CSP and the stock VS Code workbench CSP). An
//!   expression yields its awaited value; a statement body yields its `return`
//!   value or `undefined`.
//! - The value must be JSON-serialisable; circular structures, BigInt and
//!   similar come back as `err {"kind":"eval_error"}` with a serialisation
//!   message. `undefined`/functions/symbols come back as `value: null` with
//!   `undefined: true`.
//! - One pending callback per request; a late callback after a timeout is
//!   ignored. The REPL client thread blocks for at most `timeout_ms`; other
//!   clients are served concurrently.

/// Default bounded wait for one eval result, in milliseconds, from the
/// authored `DebugREPL.Eval` operation class.
pub const DefaultTimeout:u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds("DebugREPL.Eval");

/// Builds the WebView script for one eval request.
pub fn Script(ID:u64, Port:u16, Js:&str) -> Result<String, Failure> {

	let Payload = serde_json::json!({
		"__LAND_ID__": ID,
		"__LAND_JS__": Js,
		"__LAND_URL__": format!("http://127.0.0.1:{Port}/__repl__/result/"),
	});

	Ok(Script!("Binary/Host/DebugREPL/Forms/Eval")
		.replace("__LAND_BIND_PAYLOAD__", &Payload.to_string()))
}

/// Registers a callback slot, injects the relay script into the live WebView
/// and returns the slot id; cancels the slot on any failure.
fn Prepare(Js:&str) -> Result<u64, Failure> {

	let Handle = super::super::Handles::Get::Fn().ok_or_else(|| {
		Failure::New(
			"not_ready",

			"not ready: AppHandle has not been attached yet (the REPL starts \
			 in the setup preamble; retry once the main window is built)",
		)
	})?;

	let Window = {
		use tauri::Manager;

		Handle
			.get_webview_window("main")
			.or_else(|| Handle.webview_windows().into_values().next())
	};

	let Window = Window.ok_or_else(|| {
		Failure::New(
			"unavailable",

			"unavailable: this route has no WebView window to evaluate JS in \
			 (headless/service route, or the window is not built yet)",
		)
	})?;

	let Port = super::super::super::Config::BoundPort::Get()
		.unwrap_or_else(super::super::super::Config::Port::Fn);

	let ID = super::super::Callbacks::Register();

	let Script = match Script(ID, Port, Js) {
		Ok(Each) => Each,

		Err(Problem) => {
			super::super::Callbacks::Cancel(ID);

			return Err(Problem);
		},
	};

	if let Err(Error) = Window.eval(&Script) {
		super::super::Callbacks::Cancel(ID);

		return Err(Failure::With(
			"dispatch",

			format!("could not dispatch eval to the WebView: {Error}"),

			"id",

			json!(ID),
		));
	}

	Ok(ID)
}

/// Evaluates JS in the live WebView and waits for the page's result.
pub fn Run(Js:&str, Timeout:u64) -> Result<(u64, Value, bool), Failure> {

	let ID = Prepare(Js)?;

	match super::super::Callbacks::Wait(ID, Timeout) {
		Some(Ok((Value, Undefined))) => Ok((ID, Value, Undefined)),

		Some(Err(Error)) => {
			Err(Failure::With("eval_error", Error, "id", json!(ID)))
		},

		None => {
			Err(Failure::With(
				"timeout",

				format!(
					"timeout after {Timeout}ms waiting for the WebView eval result \
				 (page blocked, script did not run, or neither the \
				 DebugREPLResult Tauri relay nor the http://127.0.0.1 fetch \
				 callback reached the REPL)"
				),

				"id",

				json!(ID),
			))
		},
	}
}

/// Evaluates JS in the live WebView and returns its JSON value.
pub fn Fn(Request:&Request::DebugREPLRequestRow) -> String {

	let (Js, Timeout, Wait) = match &Request.JSON {
		Some(JSON) => {
			let Timeout = JSON
				.get("timeout_ms")
				.and_then(Value::as_u64)
				.unwrap_or(DefaultTimeout);

			let Wait =
				JSON.get("wait").and_then(Value::as_bool).unwrap_or(true);

			(
				match JSON.get("js").and_then(Value::as_str) {
					Some(Each) if !Each.trim().is_empty() => Each.to_string(),

					_ => {
						return Reply::Err(Failure::New(
							"usage",

							"usage: eval <js>  |  {\"form\":\"eval\",\"js\":\"<js>\",\
					 \"timeout_ms\":5000}",
						));
					},
				},

				Timeout,

				Wait,
			)
		},

		None => {
			let mut Js = Request.Rest.trim().to_string();

			let mut Timeout = DefaultTimeout;

			if let Some((Head, Tail)) = Js.rsplit_once("--timeout") {
				if let Ok(Parsed) = Tail.trim().parse::<u64>() {
					Timeout = Parsed;

					Js = Head.trim_end().to_string();
				}
			}

			if Js.is_empty() {
				return Reply::Err(Failure::New(
					"usage",

					"usage: eval <js> [--timeout <ms>]",
				));
			}

			(Js, Timeout, true)
		},
	};

	if !Wait {
		return match Prepare(&Js) {
			Ok(ID) => Reply::Ok(json!({ "dispatched": true, "id": ID })),

			Err(Problem) => Reply::Err(Problem),
		};
	}

	match Run(&Js, Timeout) {
		Ok((ID, Value, Undefined)) => {
			Reply::Ok(
				json!({ "id": ID, "undefined": Undefined, "value": Value }),
			)
		},

		Err(Problem) => Reply::Err(Problem),
	}
}

use serde_json::{Value, json};

use super::super::{Reply, Reply::Failure, Request};
