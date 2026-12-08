//! # CreateEffectForRequest::Authentication: the authentication methods
//!
//! ## What this is
//!
//! Answers for `Authentication.GetSession`, `Authentication.GetAccounts` and
//! `Authentication.OnSessionsChange`, building the effect that carries out each
//! one. `Matches` decides whether a method belongs here; `CreateEffect` returns
//! `None` when it does not and the built effect when it does.
//!
//! ## What it refuses
//!
//! - A method outside that list: `Matches` compares against literal names, so
//!   no neighbouring RPC method is silently absorbed by this module.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"Authentication.GetSession"
		| "Authentication.GetAccounts"
		| "Authentication.OnSessionsChange" => true,

		_ => false,
	}
}

use CommonLibrary::IPC::DTO::Target;
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::{
			Params::string_at,
			Proxy::proxy_cocoon,
		},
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
		"Authentication.GetSession" => {
			crate::effect!(run_time, {
				let provider_id = string_at(&Parameters, 0);

				let scopes = Parameters.get(1).cloned().unwrap_or(json!([]));

				let options = Parameters.get(2).cloned().unwrap_or(json!({}));

				proxy_cocoon(
					&run_time,
					Target::Enum::ExtHostAuthentication,
					"getSession",
					json!([provider_id, scopes, options]),
					5000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",
						"warn: [Authentication.GetSession] extension did not \
						 answer ({:?}); returning null",
						error
					);

					Ok(json!(null))
				})
			})
		},

		"Authentication.GetAccounts" => {
			crate::effect!(run_time, {
				let provider_id = string_at(&Parameters, 0);

				proxy_cocoon(
					&run_time,
					Target::Enum::ExtHostAuthentication,
					"getAccounts",
					json!([provider_id]),
					5000,
				)
				.await
				.or_else(|error| {
					dev_log!(
						"ipc",
						"warn: [Authentication.GetAccounts] extension did not \
						 answer ({:?}); returning []",
						error
					);

					Ok(json!([]))
				})
			})
		},

		// Notify Cocoon that an authentication provider's session list changed.
		// Payload: { providerID, added: [...], removed: [...] }
		// Cocoon fires `$onDidChangeAuthenticationSessions` on all listeners
		// (Copilot, GitHub PR, etc.) so they can refresh their session cache.
		"Authentication.OnSessionsChange" => {
			crate::effect!(_run_time, {
				let provider_id = string_at(&Parameters, 0);

				let added = Parameters.get(1).cloned().unwrap_or(json!([]));

				let removed = Parameters.get(2).cloned().unwrap_or(json!([]));

				let Payload = json!({
					"providerId": provider_id,
					"added": added,
					"removed": removed,
				});

				match crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$onDidChangeAuthenticationSessions".to_string(),
					Payload,
				)
				.await
				{
					Ok(()) => {
						dev_log!(
							"ipc",
							"[Authentication.OnSessionsChange] notified \
							 Cocoon: provider={}",
							provider_id
						);

						Ok(json!(null))
					},

					Err(error) => {
						dev_log!(
							"ipc",
							"warn: [Authentication.OnSessionsChange] Cocoon \
							 notification failed ({:?})",
							error
						);

						// Non-fatal: return null so the caller is not blocked.
						Ok(json!(null))
					},
				}
			})
		},

		_ => None,
	}
}
