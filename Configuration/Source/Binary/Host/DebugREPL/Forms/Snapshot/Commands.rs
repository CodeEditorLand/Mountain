//! # LibraryMountain::Binary::Host::DebugREPL::Forms::Snapshot::Commands: `commands` live workbench command list
//!
//! ## Contract
//!
//! - `Script() -> &'static str`: JS expression evaluated in the live WebView
//!   that enumerates the real workbench commands, in order: (1)
//!   `globalThis.__CEL_SERVICES__.CommandRegistry.getCommands()` (the workbench
//!   `CommandsRegistry`; returns a `Map<id, ICommand>`, awaited so a promise is
//!   fine too) -> `via:"command-registry"`; (2) the registry's `_commands` map
//!   -> `via:"command-registry"`; (3) `__CEL_WORKBENCH__.
//!   commands.getCommands(false)` -> `via:"workbench"`; (4) `__CEL_SERVICES__.
//!   Commands.getCommands(false)` -> `via:"services"`. `idsFrom` accepts a
//!   `Map`/iterable/object and entries that are strings, `[id, value]` pairs or
//!   `{id}` objects. Returns `{available, via, count, commands}` or
//!   `{available:false, reason}`. Pure: no handle, no I/O in Rust.
//! - `NamesOf(<Value>) -> Option<Vec<String>>`: extracts the command ids from
//!   that result (strings, `[id, ...]` pairs or `{id|key}` objects), sorted and
//!   de-duplicated; `None` when the service was unavailable or the shape is
//!   wrong. Pure.
//! - `Fn(<Request>) -> String`: default `auto` mode asks the workbench first:
//!   `ok {"source":"workbench","via":"command-registry"|"workbench"|
//!   "services","count":N,"commands":[id,...]}`. When no command registry /
//!   service answers, or the eval fails (not_ready/timeout/unavailable/
//!   eval_error), it falls back to Mountain's `ApplicationState.Extension.
//!   Registry.GetCommands()`: `ok {"source":"registry","count":N,"commands":
//!   [name,...],"fallback_reason":"..."}`. JSON `{"form":"commands","source":
//!   "registry"}` skips eval; `"source":"workbench"` disables the fallback;
//!   `"timeout_ms":N` bounds the eval (default `DefaultTimeout` = 5000 ms). A
//!   plain first word (`commands registry`, `commands workbench`) sets the same
//!   mode.
//! - Refuses with `err` when the requested source is unavailable and no
//!   fallback applies (mechanism: explicit `match` arms).
//!
//! ## Limits
//!
//! - Workbench ids come from the renderer's command registry at call time; an
//!   empty list before the workbench boots falls through and, if nothing else
//!   answers, ends at the registry fallback with `fallback_reason`.
//! - The registry fallback lists Mountain's registered command names, not the
//!   renderer's command palette.
//!
//! Because: the live `__CEL_SERVICES__.Commands` is a Sky facade exposing only
//! `executeCommand`/`onDidExecuteCommand`; the real catalog lives on
//! `__CEL_SERVICES__.CommandRegistry` (`getCommands()` returns the workbench
//! `CommandsRegistry` map of ~3000 ids, with `_commands` as the backing map).
//! Those are tried first so `commands` returns the workbench list instead of
//! falling back to the Mountain registry.

/// Default bounded wait for the workbench enumeration, in milliseconds, from
/// the authored `DebugREPL.Snapshot` operation class.
pub const DefaultTimeout: u64 =
	Hosted::Backoff::Policy::Operation_Timeout_Milliseconds(
		"DebugREPL.Snapshot",
	);

/// The WebView expression that enumerates the workbench command registry.
pub fn Script() -> &'static str {
	Script!("Binary/Host/DebugREPL/Forms/Snapshot/Commands")
}

/// Extracts sorted, de-duplicated command ids from a workbench result.
pub fn NamesOf(Value: &Value) -> Option<Vec<String>> {
	if Value.get("available").and_then(Value::as_bool) != Some(true) {
		return None;
	}

	let Items = Value.get("commands")?.as_array()?;

	let mut Names: Vec<String> = Items
		.iter()
		.filter_map(|Each| {
			match Each {
				Value::String(Text) => Some(Text.clone()),

				Value::Array(Pair) => {
					Pair.first().and_then(|First| {
						match First {
							Value::String(Text) => Some(Text.clone()),

							Other => {
								Other
									.get("id")
									.and_then(Value::as_str)
									.map(str::to_string)
							},
						}
					})
				},

				Other => {
					Other
						.get("id")
						.or_else(|| Other.get("key"))
						.and_then(Value::as_str)
						.map(str::to_string)
				},
			}
		})
		.collect();

	Names.sort();

	Names.dedup();

	Some(Names)
}

/// The sorted command names registered in Mountain's `ExtensionRegistry`.
fn Registry() -> Result<Vec<String>, Failure> {
	let State = super::StateOf()?;

	let mut Names: Vec<String> =
		State.Extension.Registry.GetCommands().keys().cloned().collect();

	Names.sort();

	Ok(Names)
}

/// Answers the `commands` form: workbench commands when reachable, else the
/// Mountain registry.
pub fn Fn(Request: &Request::DebugREPLRequestRow) -> String {
	let Mode = match &Request.JSON {
		Some(JSON) => {
			JSON.get("source")
				.and_then(Value::as_str)
				.unwrap_or("auto")
				.to_string()
		},

		None => {
			Request
				.Args
				.first()
				.cloned()
				.unwrap_or_else(|| String::from("auto"))
		},
	}
	.to_lowercase();

	let Timeout = Request
		.JSON
		.as_ref()
		.and_then(|JSON| JSON.get("timeout_ms").and_then(Value::as_u64))
		.unwrap_or(DefaultTimeout);

	if Mode == "registry" {
		return match Registry() {
			Ok(Names) => {
				Reply::Ok(json!({
					"commands": Names,
					"count": Names.len(),
					"source": "registry",
				}))
			},

			Err(Problem) => Reply::Err(Problem),
		};
	}

	match super::super::Eval::Run(Script(), Timeout) {
		Ok((_, Payload, _)) => {
			if let Some(Names) = NamesOf(&Payload) {
				return Reply::Ok(json!({
					"commands": Names,
					"count": Names.len(),
					"source": "workbench",
					"via": Payload.get("via").cloned().unwrap_or(Value::Null),
				}));
			}

			let Reason = Payload
				.get("reason")
				.and_then(Value::as_str)
				.unwrap_or(
					"workbench command registry did not expose any commands",
				)
				.to_string();

			if Mode == "workbench" {
				return Reply::Err(Failure::New(
					"unavailable",
					format!("unavailable: {Reason}"),
				));
			}

			match Registry() {
				Ok(Names) => {
					Reply::Ok(json!({
						"commands": Names,
						"count": Names.len(),
						"fallback_reason": Reason,
						"source": "registry",
					}))
				},

				Err(Problem) => Reply::Err(Problem),
			}
		},

		Err(Problem) => {
			if Mode == "workbench" {
				return Reply::Err(Problem);
			}

			match Registry() {
				Ok(Names) => {
					Reply::Ok(json!({
						"commands": Names,
						"count": Names.len(),
						"fallback_reason": format!("{}: {}", Problem.kind, Problem.message),
						"source": "registry",
					}))
				},

				Err(Fallback) => Reply::Err(Fallback),
			}
		},
	}
}

use serde_json::{Value, json};

use super::super::super::{
	Reply::{self, Failure},
	Request,
};
