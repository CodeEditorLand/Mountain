//! # CreateEffectForRequest::Authentication: the authentication methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `Authentication.GetSession`,
//!   `Authentication.GetAccounts`, `Authentication.OnSessionsChange` and the
//!   MainThread authentication methods `getSession`, `getAccounts`,
//!   `registerAuthenticationProvider`, `unregisterAuthenticationProvider`,
//!   `ensureProvider`, `removeSession`,
//!   `registerDynamicAuthenticationProvider`,
//!   `getSessionsForDynamicAuthProvider`, `promptForClientRegistration`,
//!   `promptForResourceClientSecret`, `sendDidChangeDynamicProviderInfo`,
//!   `sendDidChangeSessions`, `setSessionsForDynamicAuthProvider`,
//!   `showContinueNotification`, `showDeviceCodeModal` and `waitForUriHandler`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods and for the
//!   MainThread dynamic-provider methods.
//! - The MainThread authentication arms are backed by the live
//!   `Authentication::Trait` implementation on `MountainEnvironment`
//!   (`Environment::AuthenticationProvider`): `getSession` and `getAccounts`
//!   read stored sessions/accounts (and reverse-call the registered provider
//!   when none is stored), `registerAuthenticationProvider` /
//!   `unregisterAuthenticationProvider` /
//!   `registerDynamicAuthenticationProvider` update the provider registry, and
//!   `removeSession` removes a stored session. `sendDidChangeSessions` merges
//!   `added`/`changed` sessions into `AuthenticationSessions`, drops `removed`
//!   sessions and mirrors the event to Cocoon; a provider failure is returned
//!   as `Err(String)`.
//! - Dynamic-provider state is persisted through `Secret::Provider::Trait` (the
//!   OS keyring, app-level namespace): client registration (`{
//!   authorizationServer, clientId, clientSecret, label }`) under
//!   `dynamicAuthProvider:clientRegistration:<providerId>` and the token array
//!   under `dynamicAuthProvider:sessions:<providerId>:<clientId>`.
//!   `registerDynamicAuthenticationProvider` and
//!   `sendDidChangeDynamicProviderInfo` write the registration,
//!   `getSessionsForDynamicAuthProvider` reads the token array (`null` when
//!   absent or malformed), and `setSessionsForDynamicAuthProvider` writes it
//!   and notifies Cocoon `$onDidChangeDynamicAuthProviderTokens`.
//! - Interactive prompts use the shared pending-UI request bridge
//!   (`Environment::UserInterfaceProvider::SendUserInterfaceRequest`):
//!   `showContinueNotification` asks a Yes/No `sky://ui/show-message-request`
//!   and returns whether Yes was clicked; `showDeviceCodeModal` asks a "Copy &
//!   Continue" prompt, copies the code with `arboard` and opens the
//!   verification URI through `sky://native/openExternal`;
//!   `promptForClientRegistration` asks consent plus client-id/secret input
//!   boxes and returns `{ clientId, clientSecret? }` or `null`;
//!   `promptForResourceClientSecret` asks one password input box and stores the
//!   answer under `mcp.oauth.clientSecret:<resource>:<clientId>` (`""` for a
//!   blank answer, `null` when cancelled).
//! - `ensureProvider` answers from the provider registry (Mountain has no
//!   provider-activation callback); `waitForUriHandler` is explicitly
//!   unsupported and returns `null`.
//! - `GetSession` and `GetAccounts` MUST proxy to Cocoon's
//!   `ExtHostAuthentication` target with a 5000 ms timeout; a failed proxy logs
//!   and returns `null` or `[]`.
//! - `OnSessionsChange` merges `added` sessions into `AuthenticationSessions`,
//!   removes `removed` sessions and MUST send
//!   `$onDidChangeAuthenticationSessions` to `cocoon-main`; a failed
//!   notification is non-fatal and returns `null`.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `Authentication.GetSession`/`Authentication.GetAccounts` still surface
//!   Cocoon proxy failures as `null`/`[]` and `OnSessionsChange` returns `null`
//!   (the legacy proxy arms are non-fatal); the MainThread `getSession` /
//!   `getAccounts` arms propagate a provider failure as `Err(String)`.
//! - `waitForUriHandler` is not modelled: Mountain has no URI-callback dispatch
//!   channel (the deep-link route opens URLs through the workbench instead of
//!   resolving a pending handler), so it answers `null` rather than waiting.
//! - Workbench-internal providers (`__<extension>`, e.g. the language-model
//!   access provider) are not registered through
//!   `registerAuthenticationProvider`; `getSession`/`getAccounts` pass them to
//!   `AuthenticationProvider`, which returns or synthesizes the workbench's
//!   fake session instead of reverse-calling the extension host.
//! - The prompt bridge depends on a live Sky frontend and its 300 s
//!   `SendUserInterfaceRequest` timeout; a missing frontend or timeout surfaces
//!   as `Err(String)` (the ext host treats that as a failed prompt).
//! - `promptForResourceClientSecret` stores the secret in Mountain's keyring
//!   under the workbench's `mcp.oauth.clientSecret:` key; it does not populate
//!   the workbench's own `ISecretStorageService` cache.
//! - `Authentication::Trait::ValidateToken` is a host-side trait method only:
//!   the compiled `extHostAuthentication`/`mainThreadAuthentication` expose no
//!   `$validateToken` MainThread method, so there is no ext-host wire, reverse
//!   route or `EffectClaims` row for it and it is not reachable from this
//!   effect table.

/// Returns `true` when `MethodName` is one of the three authentication
/// methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Authentication").contains(&MethodName)
}

use Common::{
	Authentication::Trait as _,
	IPC::{DTO::Target, SkyEvent},
	Secret,
	Secret::Provider::Trait as _,
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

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

/// Builds the `ProviderID/SessionID` storage key used by
/// `AuthenticationProvider`.
fn SessionKey(ProviderID:&str, SessionID:&str) -> String {
	format!("{}/{}", ProviderID, SessionID)
}

/// Whether `Session` carries the fields `AuthenticationProvider::SessionsFor`
/// requires to deserialize an `AuthenticationSession` (so a partial event
/// payload can never poison the session registry).
fn IsSessionDto(Session:&Value) -> bool {
	Session.get("id").and_then(Value::as_str).is_some()
		&& Session.get("accessToken").and_then(Value::as_str).is_some()
		&& Session
			.get("account")
			.and_then(|Account| Account.get("id"))
			.and_then(Value::as_str)
			.is_some()
		&& Session
			.get("account")
			.and_then(|Account| Account.get("label"))
			.and_then(Value::as_str)
			.is_some()
		&& Session
			.get("scopes")
			.and_then(Value::as_array)
			.map(|Items| Items.iter().all(Value::is_string))
			.unwrap_or(false)
}

/// Reads the provider id from a named `id`/`providerId` field or positional
/// index `0`.
fn ProviderIDOf(Parameters:&Value) -> String {
	Parameters
		.get("providerId")
		.or_else(|| Parameters.get("id"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 0))
}

/// Reads the requested scopes from positional index `1` (string array or
/// `{ fallbackScopes }` WWW-Authenticate request) or a named `scopes` field.
fn ScopesOf(Parameters:&Value) -> Vec<String> {
	let Raw = Parameters
		.get(1)
		.or_else(|| Parameters.get("scopes"))
		.cloned()
		.unwrap_or_else(|| json!([]));

	let Items = match Raw {
		Value::Array(Items) => Items,

		Value::Object(Object) => {
			Object
				.get("fallbackScopes")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => Vec::new(),
	};

	Items
		.into_iter()
		.filter_map(|Each| Each.as_str().map(str::to_string))
		.collect()
}

/// Reads the `AuthenticationGetSessionOptions` object from positional index
/// `4` (`MainThreadAuthenticationShape.$getSession(providerId, scopes,
/// extensionId, extensionName, options)`) or a named `options` field.
fn SessionOptionsOf(Parameters:&Value) -> Option<Value> {
	Parameters
		.get(4)
		.or_else(|| Parameters.get("options"))
		.filter(|Each| Each.is_object())
		.cloned()
}

/// App-level keyring namespace for host-owned dynamic-provider secrets.
const AuthSecretNamespace:&str = "";

/// Secret key holding the dynamic provider's `{ authorizationServer,
/// clientId, clientSecret, label }` registration.
fn ClientRegistrationKey(ProviderID:&str) -> String {
	format!("dynamicAuthProvider:clientRegistration:{}", ProviderID)
}

/// Secret key holding the dynamic provider's token array for `ClientID`.
fn DynamicSessionsKey(ProviderID:&str, ClientID:&str) -> String {
	format!("dynamicAuthProvider:sessions:{}:{}", ProviderID, ClientID)
}

/// Reads the dynamic-provider arguments `(providerId, clientId)` from named
/// fields or positional indices `0` and `1`.
fn DynamicProviderArgs(Parameters:&Value) -> (String, String) {
	let ProviderID = Parameters
		.get("providerId")
		.or_else(|| Parameters.get("authProviderId"))
		.or_else(|| Parameters.get("id"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 0));

	let ClientID = Parameters
		.get("clientId")
		.and_then(Value::as_str)
		.map(str::to_string)
		.unwrap_or_else(|| StringAt(Parameters, 1));

	(ProviderID, ClientID)
}

/// Reads one secret from the host keyring, logging and returning `None` on
/// failure. The value is never logged.
async fn ReadSecret(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,
) -> Option<String> {
	match Environment
		.GetSecret(AuthSecretNamespace.to_string(), Key.to_string())
		.await
	{
		Ok(Value) => Value,

		Err(Error) => {
			dev_log!(
				"ipc",
				"warn: [Authentication] secret read failed for '{}': {}",
				Key,
				Error
			);

			None
		},
	}
}

/// Writes one secret to the host keyring. The value is never logged.
async fn WriteSecret(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Key:&str,

	Value:&str,
) -> Result<(), String> {
	Environment
		.StoreSecret(
			AuthSecretNamespace.to_string(),
			Key.to_string(),
			Value.to_string(),
		)
		.await
		.map_err(|Error| Error.to_string())
}

/// Builds the effect for `MethodName`, or returns `None` for a method this
/// module does not handle.
///
/// # Errors
///
/// The legacy proxy/notification arms resolve to `Ok` (failures are logged and
/// replaced by `null`/`[]`); the MainThread provider arms return `Err(String)`
/// when the provider reports a failure.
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
			effect!(run_time, {
				let provider_id = ProviderIDOf(&Parameters);

				let added = Parameters
					.get(1)
					.or_else(|| Parameters.get("added"))
					.cloned()
					.unwrap_or(json!([]));

				let removed = Parameters
					.get(2)
					.or_else(|| Parameters.get("removed"))
					.cloned()
					.unwrap_or(json!([]));

				{
					let State = &run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services;

					if let Some(Items) = added.as_array() {
						for Session in Items {
							if !IsSessionDto(Session) {
								continue;
							}

							if let Some(SessionID) = Session
								.get("id")
								.and_then(Value::as_str)
								.filter(|Text| !Text.is_empty())
							{
								State.AuthenticationSessions.Insert(
									SessionKey(&provider_id, SessionID),
									Session.clone(),
								);
							}
						}
					}

					if let Some(Items) = removed.as_array() {
						for Session in Items {
							if let Some(SessionID) = Session
								.get("id")
								.and_then(Value::as_str)
								.filter(|Text| !Text.is_empty())
							{
								State.AuthenticationSessions.Remove(
									&SessionKey(&provider_id, SessionID),
								);
							}
						}
					}
				}

				crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
					&run_time.Environment,

					&provider_id,
				)
				.await;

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
		// workbench. Answer from AuthenticationProvider's live state (stored
		// sessions, else the registered provider's reverse callback).
		"getSession" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Err("getSession: missing provider id".to_string());
				}

				let Session = run_time
					.Environment
					.GetSession(
						ProviderID,
						ScopesOf(&Parameters),
						SessionOptionsOf(&Parameters),
					)
					.await
					.map_err(|Error| {
						dev_log!(
							"ipc",
							"warn: [getSession] provider lookup failed ({})",
							Error
						);

						Error.to_string()
					})?;

				Ok(Session.unwrap_or(Value::Null))
			})
		},

		// MainThreadAuthenticationShape.$getAccounts.
		"getAccounts" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				if ProviderID.is_empty() {
					return Ok(json!([]));
				}

				let Accounts = run_time
					.Environment
					.GetAccounts(ProviderID)
					.await
					.map_err(|Error| {
						dev_log!(
							"ipc",
							"warn: [getAccounts] provider lookup failed ({})",
							Error
						);

						Error.to_string()
					})?;

				Ok(Value::Array(Accounts))
			})
		},

		// MainThreadAuthenticationShape.$registerAuthenticationProvider:
		// store the provider details in AuthenticationProviders.
		"registerAuthenticationProvider" => {
			effect!(run_time, {
				let Details = Parameters
					.get(0)
					.cloned()
					.unwrap_or_else(|| Parameters.clone());

				let ProviderID = Details
					.get("id")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| ProviderIDOf(&Parameters));

				if ProviderID.is_empty() {
					return Err(
						"registerAuthenticationProvider: empty provider \
						 id"
						.to_string(),
					);
				}

				let Label = Details
					.get("label")
					.and_then(Value::as_str)
					.unwrap_or(&ProviderID)
					.to_string();

				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle();

				run_time
					.Environment
					.RegisterAuthenticationProvider(
						ProviderID,
						Label,
						Handle,
						"cocoon-main".to_string(),
						Some(Details),
					)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$unregisterAuthenticationProvider.
		"unregisterAuthenticationProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				run_time
					.Environment
					.UnregisterAuthenticationProvider(ProviderID)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$ensureProvider: Mountain has no
		// provider-activation callback, so report whether the provider is
		// already registered without inventing a registration.
		"ensureProvider" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				let Known = run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services
					.AuthenticationProviders
					.Contains(&ProviderID);

				if !Known && !ProviderID.starts_with("__") {
					dev_log!(
						"ipc",
						"warn: [ensureProvider] provider '{}' is not \
						 registered; Mountain cannot activate extensions",
						ProviderID
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$removeSession.
		"removeSession" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				let SessionID = Parameters
					.get("sessionId")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				run_time
					.Environment
					.RemoveSession(ProviderID, SessionID)
					.await
					.map_err(|Error| Error.to_string())?;

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape dynamic-provider and interactive
		// methods.
		"getSessionsForDynamicAuthProvider" => {
			effect!(run_time, {
				let (ProviderID, ClientID) = DynamicProviderArgs(&Parameters);

				if ProviderID.is_empty() || ClientID.is_empty() {
					return Ok(Value::Null);
				}

				let Key = DynamicSessionsKey(&ProviderID, &ClientID);

				match ReadSecret(&run_time.Environment, &Key).await {
					Some(Text) => {
						match serde_json::from_str::<Value>(&Text) {
							Ok(Value::Array(Items)) => Ok(Value::Array(Items)),

							_ => {
								dev_log!(
									"ipc",
									"warn: [getSessionsForDynamicAuthProvider] \
								 invalid token array for '{}'",
									Key
								);

								Ok(Value::Null)
							},
						}
					},

					None => Ok(Value::Null),
				}
			})
		},

		// MainThreadAuthenticationShape.$promptForClientRegistration: consent
		// plus client-id/secret input boxes through the Sky prompt bridge.
		"promptForClientRegistration" => {
			effect!(run_time, {
				let AuthorizationServer = Parameters
					.get("authorizationServerUrl")
					.or_else(|| Parameters.get("authorizationServer"))
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 0));

				let Consent = crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					SkyEvent::Enum::UIShowMessageRequest.AsStr(),

					json!({
						"message": format!(
							"Dynamic Client Registration not supported for \
							 '{}'. Proceed by manually providing a client ID? \
							 Register the OAuth application with redirect URIs \
							 http://127.0.0.1:33418 and \
							 https://vscode.dev/redirect.",
							AuthorizationServer
						),
						"options": {
							"actions": [ { "title": "Proceed" } ]
						},
						"severity": "info",
					}),
				)
				.await
				.map_err(|Error| Error.to_string())?;

				if Consent.is_null() {
					return Ok(Value::Null);
				}

				let ClientIDReply = crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					SkyEvent::Enum::InputBoxShow.AsStr(),

					json!({
						"Title": "Add Client Registration Details",
						"Prompt": "Enter an existing client ID that has been \
						 registered with the following redirect URIs: \
						 http://127.0.0.1:33418, https://vscode.dev/redirect",
						"PlaceHolder": "OAuth client ID (azye39d...)",
						"IgnoreFocusOut": true,
					}),
				)
				.await
				.map_err(|Error| Error.to_string())?;

				let ClientID = ClientIDReply
					.as_str()
					.map(str::trim)
					.unwrap_or("")
					.to_string();

				if ClientID.is_empty() {
					return Ok(Value::Null);
				}

				let ClientSecretReply = crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					SkyEvent::Enum::InputBoxShow.AsStr(),

					json!({
						"Title": "Add Client Registration Details",
						"Prompt": format!(
							"(optional) Enter an existing client secret \
							 associated with the client id '{}' or leave this \
							 field blank",
							ClientID
						),
						"PlaceHolder": "OAuth client secret (wer32o50f...) or \
						 leave it blank",
						"Password": true,
						"IgnoreFocusOut": true,
					}),
				)
				.await
				.map_err(|Error| Error.to_string())?;

				let ClientSecret = ClientSecretReply
					.as_str()
					.map(str::trim)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string);

				let mut Registration = serde_json::Map::new();

				Registration.insert("clientId".to_string(), json!(ClientID));

				if let Some(ClientSecret) = ClientSecret {
					Registration.insert(
						"clientSecret".to_string(),
						json!(ClientSecret),
					);
				}

				Ok(Value::Object(Registration))
			})
		},

		// MainThreadAuthenticationShape.$promptForResourceClientSecret: one
		// password input box; the answer is persisted under the workbench's
		// `mcp.oauth.clientSecret:<resource>:<clientId>` key.
		"promptForResourceClientSecret" => {
			effect!(run_time, {
				let ResourceClientID = Parameters
					.get("resourceClientId")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 0));

				let Resource = Parameters
					.get("resource")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				if ResourceClientID.is_empty() || Resource.is_empty() {
					return Ok(Value::Null);
				}

				let Reply = crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					SkyEvent::Enum::InputBoxShow.AsStr(),

					json!({
						"Title": "Resource Client Secret Required",
						"Prompt": format!(
							"The resource at '{}' uses a per-resource client \
							 identifier '{}'. Enter the matching client \
							 secret (leave blank if none).",
							Resource, ResourceClientID
						),
						"PlaceHolder": "Resource client secret",
						"Password": true,
						"IgnoreFocusOut": true,
					}),
				)
				.await
				.map_err(|Error| Error.to_string())?;

				let Some(Text) = Reply.as_str() else {
					return Ok(Value::Null);
				};

				let Secret = Text.trim().to_string();

				let Key = format!(
					"mcp.oauth.clientSecret:{}:{}",
					Resource, ResourceClientID
				);

				let Stored = if Secret.is_empty() {
					run_time
						.Environment
						.DeleteSecret(
							AuthSecretNamespace.to_string(),
							Key.clone(),
						)
						.await
				} else {
					run_time
						.Environment
						.StoreSecret(
							AuthSecretNamespace.to_string(),
							Key.clone(),
							Secret.clone(),
						)
						.await
				};

				if let Err(Error) = Stored {
					dev_log!(
						"ipc",
						"warn: [promptForResourceClientSecret] secret store \
						 failed for '{}': {}",
						Key,
						Error
					);
				}

				Ok(json!(Secret))
			})
		},

		"registerDynamicAuthenticationProvider" => {
			effect!(run_time, {
				let Details = Parameters
					.get(0)
					.cloned()
					.unwrap_or_else(|| Parameters.clone());

				let ProviderID = Details
					.get("id")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_default();

				if ProviderID.is_empty() {
					return Err(
						"registerDynamicAuthenticationProvider: empty \
						 provider id"
							.to_string(),
					);
				}

				let Label = Details
					.get("label")
					.and_then(Value::as_str)
					.unwrap_or(&ProviderID)
					.to_string();

				let AuthorizationServer = Details
					.get("authorizationServer")
					.cloned()
					.unwrap_or(Value::Null);

				let ClientID = Details
					.get("clientId")
					.and_then(Value::as_str)
					.map(str::to_string);

				let ClientSecret = Details
					.get("clientSecret")
					.and_then(Value::as_str)
					.filter(|Text| !Text.is_empty())
					.map(str::to_string);

				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle();

				let mut ProviderOptions = Details;

				if let Some(Object) = ProviderOptions.as_object_mut() {
					Object.remove("clientSecret");
				}

				run_time
					.Environment
					.RegisterAuthenticationProvider(
						ProviderID.clone(),
						Label.clone(),
						Handle,
						"cocoon-main".to_string(),
						Some(ProviderOptions),
					)
					.await
					.map_err(|Error| Error.to_string())?;

				let Key = ClientRegistrationKey(&ProviderID);

				let Registration = json!({
					"authorizationServer": AuthorizationServer,
					"clientId": ClientID.clone().unwrap_or_default(),
					"clientSecret": ClientSecret,
					"label": Label,
				});

				let Serialized = serde_json::to_string(&Registration)
					.map_err(|Error| Error.to_string())?;

				WriteSecret(&run_time.Environment, &Key, &Serialized).await?;

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$sendDidChangeDynamicProviderInfo:
		// update the persisted client registration and the provider entry.
		"sendDidChangeDynamicProviderInfo" => {
			effect!(run_time, {
				let Details = Parameters
					.get(0)
					.cloned()
					.unwrap_or_else(|| Parameters.clone());

				let ProviderID = Details
					.get("providerId")
					.or_else(|| Details.get("id"))
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| ProviderIDOf(&Parameters));

				if ProviderID.is_empty() {
					return Err("sendDidChangeDynamicProviderInfo: missing \
						 provider id"
						.to_string());
				}

				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				if !State.AuthenticationProviders.Contains(&ProviderID) {
					return Err(format!(
						"Dynamic authentication provider '{}' is not \
						 registered",
						ProviderID
					));
				}

				let Key = ClientRegistrationKey(&ProviderID);

				let Existing =
					match ReadSecret(&run_time.Environment, &Key).await {
						Some(Text) => {
							serde_json::from_str::<Value>(&Text)
								.unwrap_or_else(|_| json!({}))
						},

						None => json!({}),
					};

				let ClientID = Details
					.get("clientId")
					.and_then(Value::as_str)
					.map(str::to_string)
					.or_else(|| {
						Existing
							.get("clientId")
							.and_then(Value::as_str)
							.map(str::to_string)
					})
					.unwrap_or_default();

				let ClientSecret = match Details.get("clientSecret") {
					Some(Value::String(Text)) => Some(Text.clone()),

					_ => {
						Existing
							.get("clientSecret")
							.and_then(Value::as_str)
							.map(str::to_string)
					},
				};

				let AuthorizationServer = Details
					.get("authorizationServer")
					.cloned()
					.or_else(|| Existing.get("authorizationServer").cloned())
					.unwrap_or(Value::Null);

				let Label = Details
					.get("label")
					.and_then(Value::as_str)
					.map(str::to_string)
					.or_else(|| {
						Existing
							.get("label")
							.and_then(Value::as_str)
							.map(str::to_string)
					});

				let Registration = json!({
					"authorizationServer": AuthorizationServer,
					"clientId": ClientID,
					"clientSecret": ClientSecret,
					"label": Label,
				});

				let Serialized = serde_json::to_string(&Registration)
					.map_err(|Error| Error.to_string())?;

				WriteSecret(&run_time.Environment, &Key, &Serialized).await?;

				State.AuthenticationProviders.UpdateEntry(
					&ProviderID,
					|Entry| {
						Entry.insert("clientId".to_string(), json!(ClientID));

						if let Some(Label) = &Label {
							Entry.insert("label".to_string(), json!(Label));
						}

						if !AuthorizationServer.is_null() {
							Entry.insert(
								"authorizationServer".to_string(),
								AuthorizationServer.clone(),
							);
						}
					},
				);

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$setSessionsForDynamicAuthProvider:
		// persist the token array and mirror the token-change notification to
		// Cocoon (`$onDidChangeDynamicAuthProviderTokens`).
		"setSessionsForDynamicAuthProvider" => {
			effect!(run_time, {
				let (ProviderID, ClientID) = DynamicProviderArgs(&Parameters);

				if ProviderID.is_empty() || ClientID.is_empty() {
					return Err("setSessionsForDynamicAuthProvider: missing \
						 provider id or client id"
						.to_string());
				}

				let Sessions = Parameters
					.get(2)
					.or_else(|| Parameters.get("sessions"))
					.cloned()
					.unwrap_or_else(|| json!([]));

				let Value::Array(Items) = Sessions else {
					return Err(
						"setSessionsForDynamicAuthProvider: sessions must \
						 be an array"
							.to_string(),
					);
				};

				let Key = DynamicSessionsKey(&ProviderID, &ClientID);

				let Serialized =
					serde_json::to_string(&Value::Array(Items.clone()))
						.map_err(|Error| Error.to_string())?;

				WriteSecret(&run_time.Environment, &Key, &Serialized).await?;

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"$onDidChangeDynamicAuthProviderTokens".to_string(),
					json!({
						"authProviderId": ProviderID,
						"clientId": ClientID,
						"tokens": Items,
					}),
				)
				.await
				{
					dev_log!(
						"ipc",
						"warn: [setSessionsForDynamicAuthProvider] Cocoon \
						 token-change notification failed ({:?})",
						Error
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadAuthenticationShape.$sendDidChangeSessions(providerId,
		// event): mirror the change event to Cocoon on the same notification
		// channel `Authentication.OnSessionsChange` uses.
		"sendDidChangeSessions" => {
			effect!(run_time, {
				let ProviderID = ProviderIDOf(&Parameters);

				let Event = Parameters
					.get(1)
					.or_else(|| Parameters.get("event"))
					.cloned()
					.unwrap_or(json!({}));

				{
					let State = &run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services;

					for Key in ["added", "changed"] {
						if let Some(Items) =
							Event.get(Key).and_then(Value::as_array)
						{
							for Session in Items {
								if !IsSessionDto(Session) {
									continue;
								}

								if let Some(SessionID) = Session
									.get("id")
									.and_then(Value::as_str)
									.filter(|Text| !Text.is_empty())
								{
									State.AuthenticationSessions.Insert(
										SessionKey(&ProviderID, SessionID),
										Session.clone(),
									);
								}
							}
						}
					}

					if let Some(Items) =
						Event.get("removed").and_then(Value::as_array)
					{
						for Session in Items {
							if let Some(SessionID) = Session
								.get("id")
								.and_then(Value::as_str)
								.filter(|Text| !Text.is_empty())
							{
								State.AuthenticationSessions.Remove(
									&SessionKey(&ProviderID, SessionID),
								);
							}
						}
					}
				}

				crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
					&run_time.Environment,

					&ProviderID,
				)
				.await;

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

		// MainThreadAuthenticationShape.$showContinueNotification(message):
		// ask Yes/No and answer whether Yes was clicked.
		"showContinueNotification" => {
			effect!(run_time, {
				let Message = Parameters
					.get("message")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 0));

				let Reply = crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					SkyEvent::Enum::UIShowMessageRequest.AsStr(),

					json!({
						"message": Message,
						"options": {
							"actions": [
								{ "title": "Yes" },
								{ "title": "No" },
							]
						},
						"severity": "warning",
					}),
				)
				.await
				.map_err(|Error| Error.to_string())?;

				let Continue = Reply
					.as_str()
					.map(|Title| Title.eq_ignore_ascii_case("Yes"))
					.unwrap_or(false);

				Ok(json!(Continue))
			})
		},

		// MainThreadAuthenticationShape.$showDeviceCodeModal(userCode,
		// verificationUri): confirm, copy the code and open the URI.
		"showDeviceCodeModal" => {
			effect!(run_time, {
				let UserCode = Parameters
					.get("userCode")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 0));

				let VerificationURI = Parameters
					.get("verificationUri")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| StringAt(&Parameters, 1));

				let Reply = crate::Environment::UserInterfaceProvider::SendUserInterfaceRequest(
					&run_time.Environment,

					SkyEvent::Enum::UIShowMessageRequest.AsStr(),

					json!({
						"message": format!(
							"Device Code Authentication\n\nYour code: {}\n\n\
							 To complete authentication, navigate to {} and \
							 enter the code above.",
							UserCode, VerificationURI
						),
						"options": {
							"actions": [ { "title": "Copy & Continue" } ]
						},
						"severity": "info",
					}),
				)
				.await
				.map_err(|Error| Error.to_string())?;

				if Reply.is_null() {
					return Ok(json!(false));
				}

				let Code = UserCode.clone();

				let Copied = match tokio::task::spawn_blocking(
					move || -> Result<(), String> {
						let mut Clipboard = arboard::Clipboard::new()
							.map_err(|Error| Error.to_string())?;

						Clipboard
							.set_text(Code)
							.map_err(|Error| Error.to_string())
					},
				)
				.await
				{
					Ok(Ok(())) => true,

					Ok(Err(Error)) => {
						dev_log!(
							"ipc",
							"warn: [showDeviceCodeModal] clipboard copy \
							 failed: {}",
							Error
						);

						false
					},

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: [showDeviceCodeModal] clipboard task \
							 failed: {}",
							Error
						);

						false
					},
				};

				if !Copied {
					return Ok(json!(false));
				}

				match run_time.Environment.ApplicationHandle.emit(
					SkyEvent::Enum::NativeOpenExternal.AsStr(),
					json!({ "url": VerificationURI }),
				) {
					Ok(()) => Ok(json!(true)),

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: [showDeviceCodeModal] open URI failed: {}",
							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		// MainThreadAuthenticationShape.$waitForUriHandler: unsupported, see
		// the Limits section above.
		"waitForUriHandler" => {
			effect!(_run_time, {
				dev_log!(
					"ipc",
					"warn: [waitForUriHandler] unsupported: Mountain has no \
					 URI-callback dispatch channel; returning null"
				);

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
