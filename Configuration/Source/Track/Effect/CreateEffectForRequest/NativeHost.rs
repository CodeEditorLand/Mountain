//! # CreateEffectForRequest::NativeHost: the native-host method
//!
//! ## What this is
//!
//! Answers for `NativeHost.OpenExternal`, building the effect that carries out
//! each one. `Matches` decides whether a method belongs here; `CreateEffect`
//! returns `None` when it does not and the built effect when it does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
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
		"NativeHost.OpenExternal" => {
			crate::effect!(_run_time, {
				let uri = string_at(&Parameters, 0);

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

				let result = tokio::task::spawn_blocking(move || {
					open::that_detached(uri_owned)
				})
				.await
				.map_err(|e| {
					format!("NativeHost.OpenExternal join error: {}", e)
				})?;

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
