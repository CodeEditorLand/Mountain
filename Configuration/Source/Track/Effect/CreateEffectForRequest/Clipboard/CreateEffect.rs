//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Clipboard::CreateEffect: clipboard effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the read or write effect and returns `None` otherwise.
//! - Both directions MUST run `arboard` inside `spawn_blocking` so a
//!   synchronous platform clipboard call does not stall the runtime.
//! - `Clipboard.Read` MUST return `""` for an empty-clipboard error and `Err`
//!   for other read failures; `Clipboard.Write` MUST return `null` on success.
//! - Refuses a method outside the list by returning `None` (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Does not read or write non-text clipboard formats.

/// Builds the clipboard effect for `MethodName`, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when the blocking task fails to join, the clipboard
/// cannot be opened, a non-empty read fails, or a write fails.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Clipboard.Read" | "readText" => {
			effect!(_run_time, {
				let result = M!(Hosted::Execution::Spawn::Blocking(Hosted::Execution::Lane::ExecutionLane::Background,

					|| -> Result<String, String> {
						crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Read_Text()
					},
				)
				.await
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

				let result = M!(Hosted::Execution::Spawn::Blocking(Hosted::Execution::Lane::ExecutionLane::Background,

					move || -> Result<(), String> {
						crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Write_Text(&text)
					},
				)
				.await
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

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt,
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
