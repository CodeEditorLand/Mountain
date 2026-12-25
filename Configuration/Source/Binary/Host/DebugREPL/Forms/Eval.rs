//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Eval: evaluate JS in the live WebView
//!
//! ## Contract
//!
//! - `Script(<Id>, <Port>, <Js>) -> Result<String, Failure>`: builds the
//!   script injected into the WebView: it direct-evals `<Js>` inside an async
//!   function (so top-level `await` works and the awaited value is taken),
//!   then POSTs `{ok, value, undefined}` or `{ok:false, error}` back to
//!   `http://127.0.0.1:<Port>/__repl__/result/<Id>`. Pure: no handle, no I/O.
//! - `Fn(<Request>) -> String`: accepts `eval <js> [--timeout <ms>]` or
//!   `{"form":"eval","js":"...","timeout_ms":N,"wait":true}`. Registers a
//!   pending callback slot, calls `WebviewWindow::eval` on the `main` window
//!   (or the first WebView window), and waits up to `timeout_ms` (default
//!   5000) for the page's callback: `ok {"id","value","undefined"}`,
//!   `err {"kind":"eval_error","id"}` for a JS throw, `err
//!   {"kind":"timeout","id"}` when no callback arrives.
//! - `wait:false` returns `ok {"id","dispatched":true}` without waiting.
//! - Refuses empty JS (`usage`), a missing handle (`not_ready`) and a route
//!   with no WebView window (`unavailable`) before injecting anything.
//!
//! ## Limits
//!
//! - Tauri's `eval` is fire-and-forget; the result only comes back through the
//!   localhost callback handled by `Http` on the REPL listener. A page whose
//!   CSP forbids `http://127.0.0.1:*` in `connect-src` (the stock VS Code
//!   workbench HTML does; Land's bundled `index.html` allows it) can run the
//!   JS but cannot post the result, which surfaces as a timeout.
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
	let Literal = serde_json::to_string(Js)
		.map_err(|Error| Failure::New("serialize", format!("could not encode JS source: {Error}")))?;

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
		"function send(b){try{fetch(url,{method:\"POST\",mode:\"cors\",\
		 headers:{\"Content-Type\":\"text/plain;charset=UTF-8\"},\
		 body:b}).catch(function(e){});}catch(e){}}",
		"function done(v){var u=(v===undefined)||(typeof v===\"function\")||\
		 (typeof v===\"symbol\");var b;try{b=JSON.stringify({ok:true,\
		 value:u?null:v,undefined:u});}catch(e){b=JSON.stringify({ok:false,\
		 error:\"result is not JSON-serializable: \"+e});}if(b===undefined)\
		 {b=JSON.stringify({ok:true,value:null,undefined:true});}send(b);}",
		"(async function(){try{var v=await eval(",
		&Literal,
		");done(v);}catch(e){var m;try{m=String(e&&e.stack||e);}catch(_)\
		 {m=\"unprintable exception\";}send(JSON.stringify({ok:false,\
		 error:m}));}})();",
		"})();",
	]
	.concat())
}

/// Evaluates JS in the live WebView and returns its JSON value.
pub fn Fn(Request:&Request::Struct) -> String {
	let (Js, Timeout, Wait) = match &Request.Json {
		Some(Json) => {
			let Js = match Json.get("js").and_then(Value::as_str) {
				Some(Each) if !Each.trim().is_empty() => Each.to_string(),

				_ => return Reply::Err(Failure::New(
					"usage",
					"usage: eval <js>  |  {\"form\":\"eval\",\"js\":\"<js>\",\
					 \"timeout_ms\":5000}",
				)),
			};

			let Timeout = Json
				.get("timeout_ms")
				.and_then(Value::as_u64)
				.unwrap_or(DefaultTimeout);

			let Wait = Json.get("wait").and_then(Value::as_bool).unwrap_or(true);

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

	let Handle = match super::super::Handles::Get::Fn() {
		Some(Each) => Each,

		None => return Reply::Err(Failure::New(
			"not_ready",
			"not ready: AppHandle has not been attached yet (the REPL starts \
			 in the setup preamble; retry once the main window is built)",
		)),
	};

	let Window = {
		use tauri::Manager;

		Handle
			.get_webview_window("main")
			.or_else(|| Handle.webview_windows().into_values().next())
	};

	let Window = match Window {
		Some(Each) => Each,

		None => return Reply::Err(Failure::New(
			"unavailable",
			"unavailable: this route has no WebView window to evaluate JS in \
			 (headless/service route, or the window is not built yet)",
		)),
	};

	let Port = super::super::super::Config::BoundPort::Get()
		.unwrap_or_else(super::super::super::Config::Port::Fn);

	let Id = super::super::Callbacks::Register();

	let Script = match Script(Id, Port, &Js) {
		Ok(Each) => Each,

		Err(Failure) => {
			super::super::Callbacks::Cancel(Id);

			return Reply::Err(Failure);
		},
	};

	if let Err(Error) = Window.eval(&Script) {
		super::super::Callbacks::Cancel(Id);

		return Reply::Err(Failure::With(
			"dispatch",
			format!("could not dispatch eval to the WebView: {Error}"),
			"id",
			json!(Id),
		));
	}

	if !Wait {
		return Reply::Ok(json!({ "id": Id, "dispatched": true }));
	}

	match super::super::Callbacks::Wait(Id, Timeout) {
		Some(Ok((Value, Undefined))) =>
			Reply::Ok(json!({ "id": Id, "value": Value, "undefined": Undefined })),

		Some(Err(Error)) => Reply::Err(Failure::With("eval_error", Error, "id", json!(Id))),

		None => Reply::Err(Failure::With(
			"timeout",
			format!(
				"timeout after {Timeout}ms waiting for the WebView eval result \
				 (page blocked, script did not run, or the page CSP blocked \
				 http://127.0.0.1:{Port} in connect-src)"
			),
			"id",
			json!(Id),
		)),
	}
}

use serde_json::{Value, json};

use super::super::{Reply, Reply::Failure, Request};
