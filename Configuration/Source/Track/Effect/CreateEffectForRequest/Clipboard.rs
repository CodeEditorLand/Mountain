//! # CreateEffectForRequest::Clipboard: the clipboard methods
//!
//! ## What this is
//!
//! Answers for `Clipboard.Read` and `Clipboard.Write`, building the effect that
//! performs the read or the write.
//!
//! ## What it refuses
//!
//! - A blocking call on the async runtime: both directions go through
//!   `spawn_blocking`, so a synchronous platform clipboard call does not stall
//!   the runtime.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Clipboard.Read" | "Clipboard.Write" => true,

		_ => false,
	}
}

use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::string_at,
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Clipboard.Read" => {
			crate::effect!(_run_time, {
				let result = tokio::task::spawn_blocking(
					|| -> Result<String, String> {
						let mut Clipboard = arboard::Clipboard::new()
							.map_err(|e| e.to_string())?;

						Clipboard.get_text().map_err(|e| e.to_string())
					},
				)
				.await
				.map_err(|e| format!("Clipboard.Read join error: {}", e))?;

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

		"Clipboard.Write" => {
			crate::effect!(_run_time, {
				let text = string_at(&Parameters, 0);

				let text_len = text.len();

				let result = tokio::task::spawn_blocking(
					move || -> Result<(), String> {
						let mut Clipboard = arboard::Clipboard::new()
							.map_err(|e| e.to_string())?;

						Clipboard.set_text(text).map_err(|e| e.to_string())
					},
				)
				.await
				.map_err(|e| format!("Clipboard.Write join error: {}", e))?;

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
