//! # CreateEffectForRequest::NativeHost: the native-host method
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `NativeHost.OpenExternal`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that opens the URI with the platform handler.
//! - `MUST NOT` open `javascript:`, `data:`, `vbscript:` or `file:` URIs and
//!   MUST reject an empty URI (mechanism: prefix `match` and early `return
//!   Err`).
//! - `MUST` run the open call inside `spawn_blocking` and return `true` on
//!   success.
//! - Refuses any other method with `Matches == false` and `CreateEffect ==
//!   None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not validate other URI schemes or the target handler; it delegates to
//!   the OS opener.

/// Returns `true` when `MethodName` is `NativeHost.OpenExternal`.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"NativeHost.OpenExternal" => true,

		_ => false,
	}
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

/// Builds the `NativeHost.OpenExternal` effect, or returns `None` for a
/// method this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when the URI is empty or uses a blocked scheme, the
/// blocking task fails to join, or the opener fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"NativeHost.OpenExternal" => {
			effect!(_run_time, {
				let uri = StringAt(&Parameters, 0);

				let lower = uri.to_ascii_lowercase();

				const BlockedSchemes:&[&str] =
					&["javascript:", "data:", "vbscript:", "file:"];

				for scheme in BlockedSchemes {
					if lower.starts_with(scheme) {
						dev_log!(
							"ipc",

							"warn: [NativeHost.OpenExternal] rejected scheme \
							 '{}': {}",
							scheme,

							uri
						);

						return Err(format!(
							"NativeHost.OpenExternal: scheme '{}' is not \
							 allowed",
							scheme
						));
					}
				}

				if uri.is_empty() {
					return Err(
						"NativeHost.OpenExternal: empty URI".to_string()
					);
				}

				let uri_owned = uri.clone();

				let result = M!(tokio::task::spawn_blocking(move || {
					open::that_detached(uri_owned)
				})
				.await
				|> Context("NativeHost.OpenExternal join error"))?;

				match result {
					Ok(()) => {
						dev_log!(
							"ipc",

							"[NativeHost.OpenExternal] opened {}",

							uri
						);

						Ok(json!(true))
					},
					Err(e) => {
						dev_log!(
							"ipc",

							"warn: [NativeHost.OpenExternal] failed uri={} \
							 error={}",
							uri,

							e
						);

						Err(e.to_string())
					},
				}
			})
		},

		_ => None,
	}
}
