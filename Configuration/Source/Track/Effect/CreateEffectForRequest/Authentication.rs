//! # CreateEffectForRequest::Authentication: the authentication methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `Authentication.GetSession`,
//!   `Authentication.GetAccounts` and `Authentication.OnSessionsChange`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those three methods.
//! - `GetSession` and `GetAccounts` MUST proxy to Cocoon's
//!   `ExtHostAuthentication` target with a 5000 ms timeout; a failed proxy logs
//!   and returns `null` or `[]`.
//! - `OnSessionsChange` MUST send `$onDidChangeAuthenticationSessions` to
//!   `cocoon-main`; a failed notification is non-fatal and returns `null`.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not surface Cocoon failures as errors; the two `Get*` methods
//!   substitute `null` or `[]` and `OnSessionsChange` returns `null`.

/// Returns `true` when `MethodName` is one of the three authentication
/// methods.
pub fn Matches(MethodName:&str) -> bool {

	match MethodName {
		"Authentication.GetSession"
		| "Authentication.GetAccounts"
		| "Authentication.OnSessionsChange" => true,

		_ => false,
	}
}

use Common::IPC::DTO::Target;

use serde_json::{Value, json};

use tauri::Runtime;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::{
			Params::StringAt,
			Proxy::ProxyCocoon,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the effect for `MethodName`, or returns `None` for a method this
/// module does not handle.
///
/// # Errors
///
/// The returned effect currently resolves to `Ok` in all three arms; proxy
/// and notification failures are logged and replaced by `null` or `[]`.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	match MethodName {
		"Authentication.GetSession" => {
			effect!(run_time, {
				let provider_id = StringAt(&Parameters, 0);

				let scopes = Parameters.get(1).cloned().unwrap_or(json!([]));

				let options = Parameters.get(2).cloned().unwrap_or(json!({}));

				ProxyCocoon(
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

					Store::Discard::Ack(Store::Discard::Reason::New(
						"Effect:Authentication",
					))
				})
			})
		},

		"Authentication.GetAccounts" => {
			effect!(run_time, {
				let provider_id = StringAt(&Parameters, 0);

				ProxyCocoon(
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
			effect!(_run_time, {
				let provider_id = StringAt(&Parameters, 0);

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

						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:Authentication",
						))
					},

					Err(error) => {
						dev_log!(
							"ipc",

							"warn: [Authentication.OnSessionsChange] Cocoon \
							 notification failed ({:?})",
							error
						);

						// Non-fatal: return null so the caller is not blocked.
						Store::Discard::Ack(Store::Discard::Reason::New(
							"Effect:Authentication",
						))
					},
				}
			})
		},

		_ => None,
	}
}
