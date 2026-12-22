//! # CreateEffectForRequest::Clipboard: the clipboard methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the methods generated
//!   `EffectClaims::Claims("Clipboard")` lists (`Clipboard.Read`,
//!   `Clipboard.Write` and the MainThread clipboard methods `readText` and
//!   `writeText`); the list is derived, not hand-listed here.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the read or write effect.
//! - Both directions MUST run `arboard` inside `spawn_blocking` so a
//!   synchronous platform clipboard call does not stall the runtime.
//! - `Clipboard.Read` MUST return `""` for an empty-clipboard error and `Err`
//!   for other read failures; `Clipboard.Write` MUST return `null` on success.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not read or write non-text clipboard formats.

/// Returns `true` when `MethodName` is `Clipboard.Read` or
/// `Clipboard.Write`.
pub fn Matches(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Clipboard").contains(&MethodName)
}

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::StringAt,
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the clipboard effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when the blocking task fails to join, the clipboard
/// cannot be opened, a non-empty read fails, or a write fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Clipboard.Read" | "readText" => {
			effect!(_run_time, {
				let result = M!(tokio::task::spawn_blocking(
					|| -> Result<String, String> {
						let mut Clipboard =
							M!(arboard::Clipboard::new() |> Text)?;

						M!(Clipboard.get_text() |> Text)
					},
				)
				.await
				|> Context("Clipboard.Read join error"))?;

				match result {
					Ok(text) => Ok(json!(text)),
					Err(e) => {
						if e.contains("empty") || e.contains("Empty") {
							Ok(json!(""))
						} else {
							dev_log!("ipc", "warn: [Clipboard.Read] {}", e);

							Err(e)
						}
					},
				}
			})
		},

		"Clipboard.Write" | "writeText" => {
			effect!(_run_time, {
				let text = StringAt(&Parameters, 0);

				let text_len = text.len();

				let result = M!(tokio::task::spawn_blocking(
					move || -> Result<(), String> {
						let mut Clipboard =
							M!(arboard::Clipboard::new() |> Text)?;

						M!(Clipboard.set_text(text) |> Text)
					},
				)
				.await
				|> Context("Clipboard.Write join error"))?;

				result.map(|()| {
					dev_log!(
						"ipc",

						"[Clipboard.Write] wrote {} byte(s)",

						text_len
					);

					json!(null)
				})
			})
		},

		_ => None,
	}
}
