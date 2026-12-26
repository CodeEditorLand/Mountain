//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Eval: evaluate JS in the live WebView
//!
//! ## Contract
//!
//! - `Script(<Id>, <Port>, <Js>) -> Result<String, Failure>`: builds the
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
//!   callback `POST http://127.0.0.1:<Port>/__repl__/result/<Id>`. Pure: no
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

/// Default bounded wait for one eval result, in milliseconds.
pub const DefaultTimeout:u64 = 5000;

/// Builds the WebView script for one eval request.
pub fn Script(Id:u64, Port:u16, Js:&str) -> Result<String, Failure> {

	let Literal = serde_json::to_string(Js).map_err(|Error| {
		Failure::New(
			"serialize",

			format!("could not encode JS source: {Error}"),
		)
	})?;

	let Id = Id.to_string();

	let Port = Port.to_string();

	Ok([
		"(function(){",

		"var id=",

		&Id,

		";",

		"var url=\"http://127.0.0.1:",

		&Port,

		"/__repl__/result/\"+id;",

		r#"function fetchSend(b){try{fetch(url,{method:"POST",mode:"cors",headers:{"Content-Type":"text/plain;charset=UTF-8"},body:b}).catch(function(e){});}catch(e){}}"#,

		r#"function relay(){try{var T=globalThis.__TAURI_INTERNALS__;if(T&&typeof T.invoke==="function"){return function(c,a){return T.invoke(c,a);};}var H=globalThis.__LAND_HOST__;if(H&&typeof H.Invoke==="function"){return function(c,a){return H.Invoke(c,a);};}}catch(e){}return null;}"#,

		r#"function send(o){var b;try{b=JSON.stringify(o);}catch(e){b=JSON.stringify({ok:false,error:"result is not JSON-serializable: "+e});}if(b===undefined){b=JSON.stringify({ok:true,value:null,undefined:true});}var p;try{p=JSON.parse(b);}catch(e){p={ok:false,error:"result is not JSON-serializable"};b=JSON.stringify(p);}var inv=relay();if(inv){try{Promise.resolve(inv("DebugREPLResult",{id:id,payload:p})).then(function(){},function(){fetchSend(b);});return;}catch(e){}}fetchSend(b);}"#,

		r#"function done(v){var u=(v===undefined)||(typeof v==="function")||(typeof v==="symbol");send({ok:true,value:u?null:v,undefined:u});}"#,

		r#"function compile(src){var AF=(async function(){}).constructor;try{return new AF("return ("+src+"\n);");}catch(e1){try{return new AF(src);}catch(e2){throw e2;}}}"#,

		r#"(async function(){try{var v=await compile("#,

		&Literal,

		r#")();done(v);}catch(e){var m;try{m=String(e&&e.stack||e);}catch(_){m="unprintable exception";}send({ok:false,error:m});}})();"#,

		"})();",
	]
	.concat())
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

	let Id = super::super::Callbacks::Register();

	let Script = match Script(Id, Port, Js) {
		Ok(Each) => Each,

		Err(Problem) => {
			super::super::Callbacks::Cancel(Id);

			return Err(Problem);
		},
	};

	if let Err(Error) = Window.eval(&Script) {
		super::super::Callbacks::Cancel(Id);

		return Err(Failure::With(
			"dispatch",

			format!("could not dispatch eval to the WebView: {Error}"),

			"id",

			json!(Id),
		));
	}

	Ok(Id)
}

/// Evaluates JS in the live WebView and waits for the page's result.
pub fn Run(Js:&str, Timeout:u64) -> Result<(u64, Value, bool), Failure> {

	let Id = Prepare(Js)?;

	match super::super::Callbacks::Wait(Id, Timeout) {
		Some(Ok((Value, Undefined))) => Ok((Id, Value, Undefined)),

		Some(Err(Error)) => {
			Err(Failure::With("eval_error", Error, "id", json!(Id)))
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

				json!(Id),
			))
		},
	}
}

/// Evaluates JS in the live WebView and returns its JSON value.
pub fn Fn(Request:&Request::Struct) -> String {

	let (Js, Timeout, Wait) = match &Request.Json {
		Some(Json) => {
			let Js = match Json.get("js").and_then(Value::as_str) {
				Some(Each) if !Each.trim().is_empty() => Each.to_string(),

				_ => {
					return Reply::Err(Failure::New(
						"usage",

						"usage: eval <js>  |  {\"form\":\"eval\",\"js\":\"<js>\",\
					 \"timeout_ms\":5000}",
					));
				},
			};

			let Timeout = Json
				.get("timeout_ms")
				.and_then(Value::as_u64)
				.unwrap_or(DefaultTimeout);

			let Wait =
				Json.get("wait").and_then(Value::as_bool).unwrap_or(true);

			(Js, Timeout, Wait)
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
			Ok(Id) => Reply::Ok(json!({ "dispatched": true, "id": Id })),

			Err(Problem) => Reply::Err(Problem),
		};
	}

	match Run(&Js, Timeout) {
		Ok((Id, Value, Undefined)) => {
			Reply::Ok(
				json!({ "id": Id, "undefined": Undefined, "value": Value }),
			)
		},

		Err(Problem) => Reply::Err(Problem),
	}
}

use serde_json::{Value, json};

use super::super::{Reply, Reply::Failure, Request};
