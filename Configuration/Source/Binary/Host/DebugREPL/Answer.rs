//! # LibraryMountain::Binary::Host::DebugREPL::Answer: answer one REPL form
//!
//! ## Contract
//!
//! - `Fn(<Line>) -> String`: parses one request (`Request::Parse`) and answers
//!   the legacy plain forms with their frozen wire shape: `ping` -> `ok pong`;
//!   `state` -> `ok pid=... uptime_ms=... watches=... debugserver=... route=...
//!   features=... ready=...`; `where` -> `ok <last watcher line>`; `log [n]` ->
//!   `ok <lines joined by " | ">`; `watch` -> `ok <all watcher lines joined by
//!   " | ">`; `source [model|app|both]` -> `ok source <which>`; `live <form>`
//!   -> `ok live <reply of form>`.
//! - Every other form is routed to `Forms::Fn` (structured `ok <json>` / `err
//!   <json>` replies); an unknown form returns `refused: unknown form
//!   \`<form>\`` and an unknown `source` name returns `refused: unknown source
//!   \`<name>\`` (mechanism: `match` with `Refused` fallbacks).
//! - `MUST NOT` panic on request input: parsing failures become `err
//!   {"kind":"parse"|"usage",...}`, watcher locks use `unwrap_or_else`, and
//!   `log`'s count falls back to 20 on unparseable input (mechanism: `Result`
//!   and `unwrap_or`).
//! - `state`'s `route=` is the requested `LandRoute` preset or `default`,
//!   `features=` is the comma-separated compiled Cargo feature list, and
//!   `ready=` is `true` only once the handle is attached and the runtime is
//!   managed.
//!
//! ## Limits
//!
//! - Legacy forms are plain text, not JSON; use `app` for the JSON overview.
//! - `source` only echoes the selected name; it does not inspect source files.

/// Answers one request line: legacy forms here, structured forms via `Forms`.
pub(in super::super) fn Fn(Line:&str) -> String {

	let Request = match Request::Parse(Line) {
		Ok(Each) => Each,

		Err(Failure) => return Reply::Err(Failure),
	};

	if let Some(Reply) = Legacy(&Request) {
		return Reply;
	}

	Forms::Fn(&Request)
}

/// Answers the legacy plain forms; `None` for any other form.
fn Legacy(Request:&Request::Struct) -> Option<String> {

	match Request.Form.as_str() {
		"ping" => Some(String::from("ok pong")),

		"state" => {
			let Watches = Buffer::Fn()
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.len();

			let Ready =
				Handles::Get::Fn().is_some() && Handles::Runtime::Fn().is_ok();

			Some(format!(
				"ok pid={} uptime_ms={} watches={} debugserver={} route={} \
				 features={} ready={}",
				std::process::id(),

				Booted::Fn().elapsed().as_millis(),

				Watches,

				std::env::var("DebugServer")
					.unwrap_or_else(|_| String::from("off")),

				Forms::Gates::Route(),

				Forms::Gates::Names().join(","),

				Ready,
			))
		},

		"where" => {
			let Back = Buffer::Fn()
				.lock()
				.unwrap_or_else(|Each| Each.into_inner())
				.back()
				.cloned()
				.unwrap_or_default();

			Some(format!("ok {Back}"))
		},

		"log" => {
			let Count:usize = match &Request.Json {
				Some(Json) => {
					Json.get("count")
						.and_then(Value::as_u64)
						.map(|Each| Each as usize)
						.unwrap_or(20)
				},

				None => {
					Request
						.Args
						.first()
						.and_then(|Each| Each.parse().ok())
						.unwrap_or(20)
				},
			};

			let Buf =
				Buffer::Fn().lock().unwrap_or_else(|Each| Each.into_inner());

			let From = Buf.len().saturating_sub(Count);

			let Lines:Vec<&str> =
				Buf.iter().skip(From).map(String::as_str).collect();

			Some(format!("ok {}", Lines.join(" | ")))
		},

		"watch" => {
			let Buf =
				Buffer::Fn().lock().unwrap_or_else(|Each| Each.into_inner());

			let Lines:Vec<&str> = Buf.iter().map(String::as_str).collect();

			Some(format!("ok {}", Lines.join(" | ")))
		},

		"source" => {
			let Which = match &Request.Json {
				Some(Json) => {
					Json.get("which")
						.and_then(Value::as_str)
						.unwrap_or("app")
						.to_string()
				},

				None => {
					Request
						.Args
						.first()
						.cloned()
						.unwrap_or_else(|| String::from("app"))
				},
			};

			match Which.as_str() {
				"model" | "app" | "both" => Some(format!("ok source {Which}")),

				_ => Some(Reply::Refused(format!("unknown source `{Which}`"))),
			}
		},

		"live" => {
			let Target = match &Request.Json {
				Some(Json) => {
					Json.get("target")
						.and_then(Value::as_str)
						.unwrap_or("state")
						.to_string()
				},

				None => {
					Request
						.Args
						.first()
						.cloned()
						.unwrap_or_else(|| String::from("state"))
				},
			};

			Some(format!("ok live {}", Fn(&Target)))
		},

		_ => None,
	}
}

use serde_json::Value;

use super::{
	super::Config::Booted,
	Buffer,
	Forms,
	Handles,
	Reply,
	Reply::Failure,
	Request,
};
