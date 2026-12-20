//! # Mountain::Track::Effect::CreateEffectForRequest::Terminal: terminal methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: returns true for the `$terminal:` prefix and the
//!   `Terminal.` prefix.
//! - `CreateEffect<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$terminal:create`, `$terminal:sendText`,
//!   `$terminal:dispose`, `Terminal.Resize`/`$terminal:resize`,
//!   `Terminal.GetProcessId`, `$terminal:show`/`Terminal.Show` and
//!   `$terminal:hide`/`Terminal.Hide`; returns `None` otherwise.
//! - `MUST` claim both the `$`-prefixed internal spelling and the dotted public
//!   spelling for resize, show and hide so neither falls through.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses a provider error by returning `Err(String)` (mechanism: `Result`
//!   mapped through `Text`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$terminal:*` or `Terminal.*` method fails in the dispatcher.
//! - Does not reject an unparseable terminal id; it falls back to `0`.
//! - Does not reject missing resize dimensions; they default to 80 columns and
//!   24 rows.
//!
//! Cohesive mechanism: `Matches` and `CreateEffect` form one `Try!` domain
//! arm.

/// Returns whether `MethodName` is a terminal method.
pub fn Matches(MethodName:&str) -> bool {

	MethodName.starts_with("$terminal:") || MethodName.starts_with("Terminal.")
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	Terminal,
	Terminal::Provider::Trait as _,
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			BoolAt,
			I64At,
			StringAt,
			U64At,
			U64AtOr,
			ValAt,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for a terminal method, or returns `None` when
/// `MethodName` is not matched.
///
/// The returned effect resolves to the provider result or an error string.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"$terminal:create" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let options = ValAt(&Parameters, 0);

				M!(provider.CreateTerminal(options).await |> Text)
			})
		},

		"$terminal:sendText" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = I64At(&Parameters, 0) as u64;

				let text = StringAt(&Parameters, 1);

				M!(provider
					.SendTextToTerminal(terminal_id, text)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"$terminal:dispose" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = I64At(&Parameters, 0) as u64;

				M!(provider
					.DisposeTerminal(terminal_id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"Terminal.Resize" | "$terminal:resize" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = match Parameters.get(0) {
					Some(Value::Number(n)) => n.as_u64().unwrap_or(0),
					Some(Value::String(s)) => {
						s.rsplit(':')
							.next()
							.and_then(|token| token.parse::<u64>().ok())
							.unwrap_or(0)
					},
					_ => 0,
				};

				let cols = U64AtOr(&Parameters, 1, 80) as u16;

				let rows = U64AtOr(&Parameters, 2, 24) as u16;

				M!(provider
					.ResizeTerminal(terminal_id, cols, rows)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		"Terminal.GetProcessId" => {
			effect!(run_time, {
				let Provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let Handle = ValAt(&Parameters, 0);

				let ID:u64 = match Handle.as_u64() {
					Some(n) => n,

					_ => {
						match Handle.as_str() {
							Some(s) => {
								s.trim_start_matches("terminal:")
									.parse()
									.unwrap_or(0)
							},

							_ => 0,
						}
					},
				};

				match Provider.GetTerminalProcessID(ID).await {
					Ok(Some(PID)) => Ok(json!(PID)),
					Ok(None) => {
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:Terminal",
						))
					},
					Err(Error) => Err(Error.to_string()),
				}
			})
		},

		// `$terminal:show` / `$terminal:hide` - Cocoon's window namespace shim
		// calls these when extensions invoke `terminal.show(preserveFocus)` or
		// `terminal.hide()`. Wire through the same `ShowTerminal` /
		// `HideTerminal` provider path that the `terminal:show` /
		// `terminal:hide` IPC handlers use so both call sites share one
		// implementation.
		"$terminal:show" | "Terminal.Show" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = U64At(&Parameters, 0);

				let preserve_focus = BoolAt(&Parameters, 1);

				M!(provider
					.ShowTerminal(terminal_id, preserve_focus)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		"$terminal:hide" | "Terminal.Hide" => {
			effect!(run_time, {
				let provider:Arc<dyn Terminal::Provider::Trait> =
					run_time.Environment.Require();

				let terminal_id = U64At(&Parameters, 0);

				M!(provider
					.HideTerminal(terminal_id)
					.await
					.map(|()| json!(null))
					|> Text)
			})
		},

		_ => None,
	}
}
