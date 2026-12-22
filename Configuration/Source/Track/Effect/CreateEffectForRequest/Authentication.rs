//! # CreateEffectForRequest::Authentication: the authentication methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `Authentication.GetSession`,
//!   `Authentication.GetAccounts`, `Authentication.OnSessionsChange` and the
//!   MainThread authentication methods `getSession`, `getAccounts`,
//!   `registerAuthenticationProvider`, `unregisterAuthenticationProvider`,
//!   `ensureProvider`, `removeSession`, `registerDynamicAuthenticationProvider`,
//!   `getSessionsForDynamicAuthProvider`, `promptForClientRegistration`,
//!   `promptForResourceClientSecret`, `sendDidChangeDynamicProviderInfo`,
//!   `sendDidChangeSessions`, `setSessionsForDynamicAuthProvider`,
//!   `showContinueNotification`, `showDeviceCodeModal` and
//!   `waitForUriHandler`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods and for the
//!   MainThread dynamic-provider methods (`sendDidChangeSessions` mirrors the
//!   event to Cocoon; optional lookups return `null`, boolean prompts return
//!   `false`, registrations are acknowledged).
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

	crate::EffectClaims::Claims("Authentication").contains(&MethodName)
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

		// MainThreadAuthenticationShape.$getSession: the extension host asks
		// the main thread for a session from a provider registered in the
		// workbench. Mountain has no authentication service yet, so the
		// honest answer is "no session".
		"getSession" => {
			effect!(_run_time, {
				dev_log!(
					"ipc",

					"warn: [getSession] no workbench authentication service; \
					 returning null"
				);

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$getAccounts.
		"getAccounts" => {
			effect!(_run_time, {
				dev_log!(
					"ipc",

					"warn: [getAccounts] no workbench authentication service; \
					 returning []"
				);

				Ok(json!([]))
			})
		},

		// MainThreadAuthenticationShape.$registerAuthenticationProvider,
		// $unregisterAuthenticationProvider and $ensureProvider: the
		// workbench provider registry is not modelled in Mountain, so these
		// are acknowledged.
		"registerAuthenticationProvider"
		| "unregisterAuthenticationProvider"
		| "ensureProvider" => {
			effect!(_run_time, {
				dev_log!(
					"ipc",

					"warn: [authentication] provider registry is not \
					 modelled; acknowledged"
				);

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$removeSession.
		"removeSession" => {
			effect!(_run_time, {
				dev_log!(
					"ipc",

					"warn: [removeSession] no workbench authentication \
					 service; acknowledged"
				);

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape dynamic-provider and interactive
		// methods. Mountain has no workbench authentication service: optional
		// lookups return `null`, boolean prompts return `false`, and
		// registrations/notifications are acknowledged.
		"getSessionsForDynamicAuthProvider" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		"promptForClientRegistration" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		"promptForResourceClientSecret" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		"registerDynamicAuthenticationProvider"
		| "sendDidChangeDynamicProviderInfo"
		| "setSessionsForDynamicAuthProvider" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// MainThreadAuthenticationShape.$sendDidChangeSessions(providerId,
		// event): mirror the change event to Cocoon on the same notification
		// channel `Authentication.OnSessionsChange` uses.
		"sendDidChangeSessions" => {
			effect!(run_time, {
				let ProviderID = StringAt(&Parameters, 0);

				let Event = Parameters.get(1).cloned().unwrap_or(json!({}));

				let Payload = json!({
					"providerId": ProviderID,
					"added": Event.get("added").cloned().unwrap_or(json!([])),
					"removed": Event.get("removed").cloned().unwrap_or(json!([])),
					"changed": Event.get("changed").cloned().unwrap_or(json!([])),
				});

				match crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),

					"$onDidChangeAuthenticationSessions".to_string(),

					Payload,
				)
				.await
				{
					Ok(()) => Ok(json!(null)),

					Err(error) => {
						dev_log!(
							"ipc",

							"warn: [sendDidChangeSessions] Cocoon \
							 notification failed ({:?})",
							error
						);

						Ok(json!(null))
					},
				}
			})
		},

		"showContinueNotification" | "showDeviceCodeModal" => {
			effect!(_run_time, { Ok(json!(false)) })
		},

		"waitForUriHandler" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		_ => None,
	}
}
