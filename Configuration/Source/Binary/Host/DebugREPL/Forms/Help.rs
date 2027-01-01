//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Help: command registry and help
//!
//! ## Contract
//!
//! - `Catalog() -> Vec<(&'static str, &'static str, &'static str)>`: every wire
//!   form with its usage line and one-line summary; this is the single source
//!   the `help` form and `rust-repl.md` mirror.
//! - `Fn(<Request>) -> String`: `help` answers `ok {"count", "forms":
//!   [{"form","usage","summary"}], "json_requests", "protocol"}`; `help <form>`
//!   answers `ok {"form","usage","summary"}`; an unknown topic answers `err
//!   {"kind":"usage",...}`.
//!
//! ## Limits
//!
//! - The catalog is static text; it never probes whether a form's backend is
//!   currently ready (`call`/`eval` may still answer `not_ready`).
//! - Aliases (`features`, `capabilities`, `configuration`) resolve to their
//!   canonical entry.

/// The static form catalog: `(form, usage, summary)`.
pub fn Catalog() -> Vec<(&'static str, &'static str, &'static str)> {

	vec![
		("ping", "ping", "Legacy: liveness probe; replies `ok pong`."),

		(
			"state",

			"state",

			"Legacy: one-line process summary (`pid`, `uptime_ms`, `watches`, \
			 `debugserver`, `route`, `features`, `ready`).",
		),

		("where", "where", "Legacy: last watcher line."),

		(
			"log",

			"log [n]",

			"Legacy: last n (default 20) watcher lines joined with ` | `.",
		),

		("watch", "watch", "Legacy: the whole watcher ring."),

		(
			"source",

			"source [model|app|both]",

			"Legacy: echoes the selected source name.",
		),

		(
			"live",

			"live <form>",

			"Legacy: answers <form> with an `ok live ` prefix.",
		),

		(
			"help",

			"help [form]",

			"List every form, or one form's usage and summary.",
		),

		(
			"call",

			"call <method> [params-json]",

			"Dispatch any Mountain renderer IPC method through \
			 DispatchRendererMethod; replies `ok {\"method\",\"result\"}` or \
			 `err {\"kind\":\"dispatch|timeout|not_ready\",...}`.",
		),

		(
			"alert",

			"alert <message...> [--title <t>] [--type info|warning|error] \
			 [--detail <d>] [--wait] [--timeout <ms>]",
			"Open a native message dialog through NativeHost ShowMessageBox; \
			 async by default, returns `ok {alert record}`.",
		),

		("alerts", "alerts", "List the bounded alert ledger (newest last)."),

		("last-alert", "last-alert", "Most recent alert record or null."),

		(
			"eval",

			"eval <js> [--timeout <ms>]",

			"Evaluate JS in the live WebView (expressions, top-level await and \
			 statement bodies with `return`) and return its JSON value via the \
			 DebugREPLResult relay or the localhost callback: `ok \
			 {\"id\",\"value\",\"undefined\"}`.",
		),

		(
			"ui",

			"ui <command> [args-json] [--timeout <ms>]",

			"Run a VS Code workbench command in the live WebView through \
			 __CEL_WORKBENCH__.commands.executeCommand or \
			 __CEL_SERVICES__.Commands.executeCommand; `ok \
			 {\"command\",\"via\",\"result\",\"serialized\",\"note\"}` \
			 (non-serialisable results are ok with serialized:false).",
		),

		(
			"gates",

			"gates | features",

			"Compiled Cargo features, runtime env flags and build info.",
		),

		(
			"availability",

			"availability | capabilities",

			"Runtime feature availability: selected profile, per-feature state \
			 (Native/Reactor/Legacy/Echo/UpstreamShim/Extension/Cocoon/\
			 Unavailable/Degraded), capabilities, fallbacks and warnings.",
		),

		(
			"app",

			"app",

			"JSON overview: process, readiness, route, lifecycle phase, counts; \
			 documents/active document from the live renderer with Rust-state \
			 fallback.",
		),

		(
			"window",

			"window",

			"Application window DTO plus live Tauri windows (title, url, \
			 visibility, size).",
		),

		(
			"workspace",

			"workspace",

			"Workspace folders, trust, real workspace configuration layer \
			 (ApplicationState slot or workspace settings file), active \
			 document and open documents (live renderer with state fallback).",
		),

		(
			"dto",

			"dto",

			"DTO/model snapshot: window state, workspace folders, open document \
			 summaries (renderer models or Rust state), configuration key \
			 counts with workspace provenance.",
		),

		(
			"extensions",

			"extensions",

			"Scanned extensions, scan paths, registered commands and proposed \
			 APIs.",
		),

		(
			"icons",

			"icons",

			"Live icon snapshot: codicon font state, `.codicon` DOM counts, \
			 codicon stylesheet/asset info and scanned extension icon paths.",
		),

		(
			"config",

			"config | configuration",

			"Merged effective configuration, real workspace layer \
			 (ApplicationState slot or workspace settings file) and memory \
			 layer, with workspace source/path/reason.",
		),

		(
			"commands",

			"commands [auto|workbench|registry]",

			"Workbench command ids from __CEL_SERVICES__.CommandRegistry.\
			 getCommands() / _commands (then workbench/services getCommands) \
			 via eval, falling back to Mountain's ExtensionRegistry command \
			 names.",
		),

		(
			"effects",

			"effects | effect-ledger",

			"Runtime effect ledger snapshot (`land.effect-ledger/1`): entries, \
			 per-correlation counters, duplicate targets and evictions for \
			 Mountain's user-visible effects.",
		),
	]
}

/// Answers `help [form]`.
pub fn Fn(Request:&Request::DebugREPLRequestRow) -> String {

	let Topic = match &Request.JSON {
		Some(JSON) => {
			JSON.get("topic")
				.and_then(Value::as_str)
				.or_else(|| {
					JSON.get("form")
						.and_then(Value::as_str)
						.filter(|Each| !Each.eq_ignore_ascii_case("help"))
				})
				.map(str::to_string)
		},

		None => Request.Args.first().cloned(),
	};

	let Catalog = Catalog();

	match Topic {
		None => {
			Reply::Ok(json!({
				"count": Catalog.len(),
				"forms": Catalog
					.iter()
					.map(|(Form, Usage, Summary)| json!({
						"form": Form,
						"summary": Summary,
						"usage": Usage,
					}))
					.collect::<Vec<_>>(),
				"json_requests": "A line starting with `{` is a JSON request: \
				 {\"form\":\"call\",\"method\":\"...\",\"params\":...}. New forms \
				 answer `ok <json>` or `err <json>`.",
				"protocol": "One request per line; one reply per line; blank lines \
				 ignored; max line 1048576 bytes; localhost only.",
			}))
		},

		Some(Topic) => {
			let Key = Topic.trim().to_lowercase();

			match Catalog.iter().find(|(Form, ..)| {
				*Form == Key
					|| (*Form == "gates" && Key == "features")

					|| (*Form == "availability" && Key == "capabilities")

					|| (*Form == "config" && Key == "configuration")
			}) {
				Some((Form, Usage, Summary)) => {
					Reply::Ok(json!({
						"form": Form,
						"summary": Summary,
						"usage": Usage,
					}))
				},

				None => {
					Reply::Err(Failure::New(
						"usage",

						format!(
							"unknown help topic `{Topic}`; run `help` for the form list"
						),
					))
				},
			}
		},
	}
}

use serde_json::{Value, json};

use super::super::{Reply, Reply::Failure, Request};
