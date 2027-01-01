//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Icons: `icons` live icon snapshot
//!
//! ## Contract
//!
//! - `Script() -> &'static str`: JS expression evaluated in the live WebView
//!   that returns real icon data: `font` (`document.fonts.check("16px
//!   codicon")`, `document.fonts.size`, codicon `FontFace` entries with
//!   `status`), `dom` (`.codicon` element count, distinct `codicon-*` classes
//!   with counts, computed `fontFamily` samples), and `assets` (codicon
//!   stylesheet `<link>` hrefs with rule counts, same-origin `codicon.css` /
//!   `codicon-modifiers.css` fetch status and byte length, and loaded
//!   `codicon*` resource-timing entries such as the `.ttf`). Pure: no handle,
//!   no I/O in Rust.
//! - `Fn() -> String`: runs `Script` through `Forms::Eval::Run` (bounded wait
//!   `DefaultTimeout` = 5000 ms) and answers `ok {"source":"webview","font":
//!   {...}|null,"dom":{...}|null,"assets":[...],"extension_icons":[{"
//!   identifier", "icon"},...]|null}`. `extension_icons` is the real Rust-side
//!   list of scanned extensions that declare an `icon` path (from
//!   `ApplicationState.Extension.ScannedExtensions`), or `null` when state is
//!   not readable.
//! - Refuses with the eval failure unchanged when the WebView cannot be
//!   reached: `err {"kind":"not_ready"}` (no handle yet), `err
//!   {"kind":"unavailable"}` (no WebView window on this route), `err
//!   {"kind":"timeout"}` (no result reached the REPL) or `err {"kind":
//!   "eval_error"}` (the page script threw).
//!
//! ## Limits
//!
//! - Every section is collected in the page inside its own `try`/`catch`; a
//!   missing `document.fonts` or a blocked fetch yields `null`/an `error` entry
//!   for that section, never invented values.
//! - DOM data reflects the main window's document at the moment of the call; an
//!   empty `.codicon` count before the workbench renders is real data.
//! - Extension icons are manifest paths, not file contents; the renderer
//!   resolves them.

/// Default bounded wait for the icon snapshot, in milliseconds, from the
/// authored `DebugREPL.Snapshot` operation class.
pub const DefaultTimeout:u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds(
		"DebugREPL.Snapshot",
	);

/// The WebView expression that collects codicon font, DOM and asset facts.
pub fn Script() -> &'static str {

	Script!("Binary/Host/DebugREPL/Forms/Snapshot/Icons")
}

/// Lists scanned extensions that declare an icon path (real Rust-side data).
fn ExtensionIcons() -> Value {

	match super::StateOf() {
		Ok(State) => {
			let mut List:Vec<Value> = State
				.Extension
				.ScannedExtensions
				.GetAll()
				.into_iter()
				.filter_map(|(Identifier, Description)| {
					Description.Icon.filter(|Icon| !Icon.trim().is_empty()).map(
						|Icon| json!({ "icon": Icon, "identifier": Identifier }),
					)
				})
				.collect();

			List.sort_by(|A, B| {
				A.get("identifier")
					.and_then(Value::as_str)
					.cmp(&B.get("identifier").and_then(Value::as_str))
			});

			Value::Array(List)
		},

		Err(_) => Value::Null,
	}
}

/// Answers the `icons` form from the live WebView plus extension icon paths.
pub fn Fn() -> String {

	match super::super::Eval::Run(Script(), DefaultTimeout) {
		Ok((_, Payload, _)) => {
			if let Some(Object) = Payload.as_object() {
				let mut Out = Object.clone();

				Out.insert(
					String::from("source"),

					Value::String(String::from("webview")),
				);

				Out.insert(String::from("extension_icons"), ExtensionIcons());

				Reply::Ok(Value::Object(Out))
			} else {
				Reply::Err(Failure::New(
					"dispatch",

					format!("unexpected icons bridge result: {Payload}"),
				))
			}
		},

		Err(Problem) => Reply::Err(Problem),
	}
}

use serde_json::{Value, json};

use super::super::super::Reply::{self, Failure};
