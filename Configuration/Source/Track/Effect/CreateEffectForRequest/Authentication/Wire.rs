//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::Wire: the `auth:*` IPC wire contract
//!
//! ## Contract
//!
//! - `Fn(<Command>, <Arguments>, <Environment>) -> Result<Value, String>` serves
//!   the four `auth:*` provider-relay wires natively through
//!   `Common::Authentication::Trait` on the Mountain environment; no wire is
//!   forwarded to Cocoon. The wires are matched by their shared
//!   `Store::Foundation::Vocabulary::IPC` constants (`Auth_Get_Sessions`,
//!   `Auth_Create_Session`, `Auth_Remove_Session`, `Auth_Validate_Token`), the
//!   same vocabulary the channel table and the Wind mirror project.
//! - Argument forms: every wire accepts positional arguments (array) or one
//!   named object.
//!   - `auth:getSessions`: `[]`, `[providerId]`, `[providerId, scopes]`,
//!     `[providerId, scopes, options]` or `{ providerId | id, scopes?, options? }`.
//!     Without a `providerId` it returns every stored session across providers
//!     (`AuthenticationProvider::SessionsFor::All`); with one it calls
//!     `GetSessions(providerId, scopes, options)` and returns the JSON array.
//!   - `auth:createSession`: `[providerId, scopes?, options?]` or
//!     `{ providerId | id, scopes?, options? }` -> `CreateSession(...)` returns
//!     the created session object.
//!   - `auth:removeSession`: `[providerId, sessionId]` or
//!     `{ providerId | id, sessionId }` -> `RemoveSession(...)` answers `null`.
//!   - `auth:validateToken`: `[providerId, token]` or
//!     `{ providerId | id, token }` -> `ValidateToken(...)` returns the verdict.
//!   `scopes` is a string array or `{ fallbackScopes: string[] }` (shared
//!   `Parameters::ScopesOf`); `options` must be an object (positional index 2 or
//!   the named `options` field).
//! - Refuses an unknown `auth:*` wire, a missing `providerId` on
//!   create/remove/validate, a missing `sessionId`/`token`, and any trait error
//!   with the error text (mechanism: `Result<Value, String>`).
//!
//! ## Limits
//!
//! - `auth:getSessions` without a provider reads only the in-memory session
//!   registry (it does not probe extension providers); a provider id triggers
//!   the registered provider's reverse callback through the trait.
//! - Does not open an interactive flow itself: the extension provider's
//!   `createSession` reverse callback owns prompts and browser/device-code
//!   flows.
//! - No subscription wire: session-change notifications go to Cocoon through
//!   `NotifySessionsChanged` (`$onDidChangeAuthenticationSessions`).
//! - Ready to fold into the Surface framework: the four channels, their
//!   `RequestResponse` pattern, `Auth` capability and Mountain owner are
//!   recorded on task-52 for `SurfaceDescriptor` derivation.

/// Serves one `auth:*` wire natively through `Common::Authentication::Trait`.
pub async fn Fn(
	Command:&str,

	Arguments:&[Value],

	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) -> Result<Value, String> {
	let Parameters = match Arguments {
		[Only] if Only.is_object() => Only.clone(),

		_ => Value::Array(Arguments.to_vec()),
	};

	match Command {
		Store::Foundation::Vocabulary::IPC::Auth_Get_Sessions => {
			let ProviderID = ProviderIDOf::Fn(&Parameters);

			let Scopes = ScopesOf::Fn(&Parameters);

			let Options = OptionsOf::Fn(&Parameters);

			if ProviderID.is_empty() {
				let State = &Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Sessions = crate::Environment::AuthenticationProvider::SessionsFor::All(State)
					.map_err(|Error| Error.to_string())?;

				return serde_json::to_value(Sessions)
					.map_err(|Error| Error.to_string());
			}

			let Sessions = Environment
				.GetSessions(ProviderID, Scopes, Options)
				.await
				.map_err(|Error| Error.to_string())?;

			serde_json::to_value(Sessions).map_err(|Error| Error.to_string())
		},

		Store::Foundation::Vocabulary::IPC::Auth_Create_Session => {
			let ProviderID = RequiredProviderOf(&Parameters, "auth:createSession")?;

			Environment
				.CreateSession(
					ProviderID,
					ScopesOf::Fn(&Parameters),
					OptionsOf::Fn(&Parameters),
				)
				.await
				.map_err(|Error| Error.to_string())
		},

		Store::Foundation::Vocabulary::IPC::Auth_Remove_Session => {
			let ProviderID = RequiredProviderOf(&Parameters, "auth:removeSession")?;

			let SessionID = NamedTextOf(&Parameters, "sessionId", 1);

			if SessionID.is_empty() {
				return Err("auth:removeSession: missing sessionId".to_string());
			}

			Environment
				.RemoveSession(ProviderID, SessionID)
				.await
				.map_err(|Error| Error.to_string())?;

			Ok(Value::Null)
		},

		Store::Foundation::Vocabulary::IPC::Auth_Validate_Token => {
			let ProviderID = RequiredProviderOf(&Parameters, "auth:validateToken")?;

			let Token = NamedTextOf(&Parameters, "token", 1);

			if Token.is_empty() {
				return Err("auth:validateToken: missing token".to_string());
			}

			Environment
				.ValidateToken(ProviderID, Token)
				.await
				.map_err(|Error| Error.to_string())
		},

		Other => Err(format!("Unknown auth wire: {Other}")),
	}
}

/// Reads the required provider id for a wire, refusing an empty one.
fn RequiredProviderOf(Parameters:&Value, Wire:&str) -> Result<String, String> {
	let ProviderID = ProviderIDOf::Fn(Parameters);

	if ProviderID.is_empty() {
		return Err(format!("{Wire}: missing providerId"));
	}

	Ok(ProviderID)
}

/// Reads a named string field or the positional string at `Index`.
fn NamedTextOf(Parameters:&Value, Name:&str, Index:usize) -> String {
	Parameters
		.get(Name)
		.and_then(Value::as_str)
		.map(str::to_string)
		.or_else(|| {
			Parameters
				.get(Index)
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.unwrap_or_default()
}

/// Reads the session options object from positional index 2 or the named
/// `options` field.
fn OptionsOf(Parameters:&Value) -> Option<Value> {
	Parameters
		.get(2)
		.or_else(|| Parameters.get("options"))
		.filter(|Each| Each.is_object())
		.cloned()
}

use serde_json::Value;

use Common::Authentication::Trait as _;

use super::Parameters::{ProviderIDOf, ScopesOf};
