//! # LibraryMountain::Environment::AuthenticationProvider: `Authentication::Trait` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Authentication::Trait` for `MountainEnvironment` on
//!   top of `ApplicationState.Feature.MainThread.Services`
//!   (`AuthenticationProviders`, `AuthenticationSessions`) and the existing
//!   Cocoon reverse routes `ExtHostAuthentication$getSession` and
//!   `ExtHostAuthentication$getAccounts`.
//! - `RegisterAuthenticationProvider` stores `{ id, providerId, label, handle,
//!   sidecar, options, registeredAt }` keyed by `ProviderID`;
//!   `UnregisterAuthenticationProvider` removes the provider and every session
//!   keyed `ProviderID/sessionId`, notifying Cocoon
//!   `$onDidChangeAuthenticationSessions` with the removed sessions.
//! - Sessions are stored under the key `ProviderID/SessionID` as serialised
//!   `DTO::AuthenticationSession` values (camelCase: `id`, `accessToken`,
//!   `account`, `scopes`).
//! - `GetSession` first answers from the stored sessions whose `Scopes` cover
//!   every requested scope; when none matches and the provider is registered it
//!   reverse-calls `ExtHostAuthentication$getSession` with `[ProviderID,
//!   Scopes, Options]` (5 s timeout) and stores the returned session.
//!   `GetAccounts` derives unique accounts from the stored sessions and
//!   otherwise reverse-calls `ExtHostAuthentication$getAccounts`.
//! - `GetSessions` returns the stored sessions of `ProviderID` matching every
//!   requested scope; when none is stored and the provider is registered it
//!   reverse-calls `ExtHostAuthentication$getSessions` (`[ProviderID, Scopes,
//!   Options]`), stores the returned sessions and returns them. `CreateSession`
//!   reverse-calls `ExtHostAuthentication$createSession` (`[ProviderID, Scopes,
//!   Options]` with the caller's object or `{}`), stores the returned session
//!   and notifies Cocoon with the added session. An unregistered non-internal
//!   provider is refused with `InvalidArgument`; a proxy failure is `IPCError`.
//! - Workbench-internal providers (`__<extension>`, e.g. the language-model
//!   access provider) are not registered through
//!   `RegisterAuthenticationProvider`. `GetSession` returns a stored internal
//!   session when present and otherwise synthesizes the workbench's fake
//!   session (`fake-session` / `fake-access-token`, account id = provider id,
//!   label `Language Models`, requested scopes), stores it, notifies Cocoon and
//!   re-evaluates the chat model access list. `CreateSession` synthesizes the
//!   same session instead of rejecting the unknown provider.
//! - `RemoveSession` reverse-calls `ExtHostAuthentication$removeSession`
//!   (`[ProviderID, SessionID]`) for a registered non-internal provider, then
//!   removes the stored session `ProviderID/SessionID` and notifies Cocoon with
//!   the removed session. Removing an unknown stored session is an idempotent
//!   no-op after the provider callback; an unregistered provider only removes
//!   the local snapshot.
//! - `ValidateToken` reports `{ valid, providerId, sessionId? }` by comparing
//!   `Token` with the stored session access tokens for `ProviderID`.
//! - After a session is stored or removed (`GetSession`/`GetSessions` reverse
//!   results, `CreateSession`, `RemoveSession`,
//!   `UnregisterAuthenticationProvider`), calls
//!   `MainThreadLanguageModels::NotifyAuthenticationAccessChanged` so the chat
//!   model access list reacts to `__<extension>/...` session changes.
//! - `OnDidChangeSessions` records its `ListenerHandle` through
//!   `SubscriptionProvider` under `authentication.onDidChangeSessions`.
//! - Refuses an empty provider id with `InvalidArgument`; a proxy or missing
//!   runtime failure is `IPCError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Cocoon's reverse table maps `ExtHostAuthentication$getSession`,
//!   `$getSessions`, `$createSession`, `$removeSession`,
//!   `$getSessionsFromChallenges`, `$createSessionFromChallenges`,
//!   `$registerDynamicAuthProvider` and `$registerXaaAuthProvider` (plus the
//!   notification routes `$onDidChangeAuthenticationSessions`,
//!   `$onDidUnregisterAuthenticationProvider` and
//!   `$onDidChangeDynamicAuthProviderTokens`). The Common trait now exposes
//!   `GetSessionsFromChallenges`, `CreateSessionFromChallenges`,
//!   `RegisterDynamicAuthProvider`, `RegisterXaaAuthProvider` and
//!   `OnDidChangeDynamicAuthProviderTokens`, and Mountain implements them
//!   through those routes; `validateSession` is not invoked (the compiled
//!   main-thread service exposes no `$validateSession` callback).
//! - `AccessToken` is stored in memory as part of the session DTO and is never
//!   logged here.
//! - Session-change events are delivered to Cocoon via
//!   `$onDidChangeAuthenticationSessions`; the `SubscriptionProvider` records
//!   listeners only (reserved bookkeeping, not consulted for delivery).
//! - `ValidateToken` is a host-side trait method only: the compiled
//!   `extHostAuthentication`/`mainThreadAuthentication` expose no
//!   `$validateToken` MainThread method, so there is no ext-host wire, reverse
//!   route or `EffectClaims` row for it.
//! - Internal-provider sessions use the default `Language Models` account
//!   label; a custom extension `accountLabel` from language-model metadata is
//!   not visible to Mountain.
//! - `CreateSession` carries an `Options` parameter in the Common trait; the
//!   `$createSession` reverse call forwards the object options and sends `{}`
//!   when the caller omits them. `CreateSessionFromChallenges` does the same.

use std::sync::Arc;

use Common::{Authentication, Error::Common as Error_Common, IPC::DTO::Target};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;

use super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::{
	ApplicationState::State::FeatureState::MainThreadFeatures::ServiceState,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
};

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Builds an `InvalidArgument` error.
fn Invalid(ArgumentName:&str, Reason:String) -> Error_Common::Enum {
	Error_Common::Enum::InvalidArgument {
		ArgumentName:ArgumentName.to_string(),

		Reason,
	}
}

/// Builds the session registry key `ProviderID/SessionID`. Shared with the
/// authentication effect, which used to carry an identical copy.
pub(crate) fn SessionKey(ProviderID:&str, SessionID:&str) -> String {
	format!("{}/{}", ProviderID, SessionID)
}

/// Returns the managed `ApplicationRunTime`, or `None` when it is absent.
fn RuntimeOf(
	Environment:&MountainEnvironment,
) -> Option<Arc<ApplicationRunTime>> {
	Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
}

/// Reports whether `Session` grants every requested scope.
fn ScopesMatch(
	Session:&Authentication::DTO::AuthenticationSession,

	Requested:&[String],
) -> bool {
	Requested.iter().all(|Scope| Session.Scopes.contains(Scope))
}

/// Reads every stored session of `ProviderID` from `State`.
fn SessionsFor(
	State:&ServiceState,

	ProviderID:&str,
) -> Result<Vec<Authentication::DTO::AuthenticationSession>, Error_Common::Enum>
{
	let Prefix = format!("{}/", ProviderID);

	let mut Sessions = Vec::new();

	for Key in State.AuthenticationSessions.Keys() {
		if !Key.starts_with(&Prefix) {
			continue;
		}

		let Some(Stored) = State.AuthenticationSessions.Get(&Key) else {
			continue;
		};

		let Parsed = serde_json::from_value::<
			Authentication::DTO::AuthenticationSession,
		>(Stored)
		.map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!(
					"AuthenticationSessions['{}']: {}",
					Key, Error
				),
			}
		})?;

		Sessions.push(Parsed);
	}

	Ok(Sessions)
}

/// Whether `ProviderID` is a workbench-internal provider (`__<extension>`),
/// such as the language-model access provider. The workbench registers these
/// itself (not through `RegisterAuthenticationProvider`), so Mountain
/// synthesizes the same fake session its `LanguageModelAccessAuthProvider`
/// creates instead of reverse-calling the extension host.
fn IsInternalProvider(ProviderID:&str) -> bool { ProviderID.starts_with("__") }

/// Builds the fake internal-provider session (`fake-session` /
/// `fake-access-token`, account id = provider id, default account label).
fn InternalSession(
	ProviderID:&str,

	Scopes:&[String],
) -> Authentication::DTO::AuthenticationSession {
	Authentication::DTO::AuthenticationSession {
		ID:"fake-session".to_string(),

		AccessToken:"fake-access-token".to_string(),

		Account:Authentication::DTO::AuthenticationAccount {
			ID:ProviderID.to_string(),

			Label:"Language Models".to_string(),
		},

		Scopes:Scopes.to_vec(),
	}
}

/// Serializes one session DTO for storage or return.
fn SerializeSession(
	Session:&Authentication::DTO::AuthenticationSession,
) -> Result<Value, Error_Common::Enum> {
	serde_json::to_value(Session).map_err(|Error| {
		Error_Common::Enum::SerializationError {
			Description:format!("AuthenticationSession: {}", Error),
		}
	})
}

/// Stores a synthesized internal-provider session, notifies Cocoon and
/// re-evaluates the chat model access list.
async fn StoreInternalSession(
	Environment:&MountainEnvironment,

	ProviderID:&str,

	Session:&Authentication::DTO::AuthenticationSession,
) -> Result<Value, Error_Common::Enum> {
	let Serialized = SerializeSession(Session)?;

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.AuthenticationSessions
		.Insert(SessionKey(ProviderID, &Session.ID), Serialized.clone());

	NotifySessionsChanged(ProviderID, vec![Serialized.clone()], Vec::new())
		.await;

	crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
		Environment,

		ProviderID,
	)
	.await;

	Ok(Serialized)
}

/// Sends `$onDidChangeAuthenticationSessions` to `cocoon-main`, logging and
/// swallowing failures.
async fn NotifySessionsChanged(
	ProviderID:&str,

	Added:Vec<Value>,

	Removed:Vec<Value>,
) {
	let Payload = json!({
		"added": Added,

		"providerId": ProviderID,

		"removed": Removed,
	});

	if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$onDidChangeAuthenticationSessions".to_string(),
		Payload,
	)
	.await
	{
		crate::dev_log!(
			"ipc",
			"warn: [AuthenticationProvider] session-change notification \
			 failed for '{}': {:?}",
			ProviderID,
			Error
		);
	}
}

#[async_trait]
impl Authentication::Trait for MountainEnvironment {
	/// Returns the first stored session matching `Scopes`, or asks the
	/// extension host when the provider is registered.
	async fn GetSession(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,

		Options:Option<Value>,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Sessions = SessionsFor(State, &ProviderID)?;

		if IsInternalProvider(&ProviderID) {
			if let Some(Session) = Sessions.into_iter().next() {
				return Ok(Some(SerializeSession(&Session)?));
			}

			let Session = InternalSession(&ProviderID, &Scopes);

			return Ok(Some(
				StoreInternalSession(self, &ProviderID, &Session).await?,
			));
		}

		if let Some(Session) =
			Sessions.into_iter().find(|Session| ScopesMatch(Session, &Scopes))
		{
			return Ok(Some(SerializeSession(&Session)?));
		}

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Ok(None);
		}

		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"getSession",
			json!([ProviderID, Scopes, OptionsValue]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.GetSession failed: {}",
					Error
				),
			}
		})?;

		if Answer.is_null() {
			return Ok(None);
		}

		if let Ok(Session) = serde_json::from_value::<
			Authentication::DTO::AuthenticationSession,
		>(Answer.clone())
		{
			if let Ok(Serialized) = serde_json::to_value(&Session) {
				State
					.AuthenticationSessions
					.Insert(SessionKey(&ProviderID, &Session.ID), Serialized);
			}
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
			self,

			&ProviderID,
		)
		.await;

		Ok(Some(Answer))
	}

	/// Returns every account derived from the stored sessions, or asks the
	/// extension host when no session is stored.
	async fn GetAccounts(
		&self,

		ProviderID:String,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Sessions = SessionsFor(State, &ProviderID)?;

		if !Sessions.is_empty() {
			let mut Accounts = Vec::new();

			let mut Seen = std::collections::BTreeSet::new();

			for Session in Sessions {
				if Seen.insert(Session.Account.ID.clone()) {
					let Serialized = serde_json::to_value(&Session.Account)
						.map_err(|Error| {
							Error_Common::Enum::SerializationError {
								Description:format!(
									"AuthenticationAccount: {}",
									Error
								),
							}
						})?;

					Accounts.push(Serialized);
				}
			}

			return Ok(Accounts);
		}

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Ok(Vec::new());
		}

		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let Answer = ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"getAccounts",
			json!([ProviderID]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.GetAccounts failed: {}",
					Error
				),
			}
		})?;

		Ok(Answer.as_array().cloned().unwrap_or_default())
	}

	/// Registers an authentication provider for `ProviderID`.
	async fn RegisterAuthenticationProvider(
		&self,

		ProviderID:String,

		Label:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Invalid(
				"ProviderID",
				"An authentication provider requires a non-empty id"
					.to_string(),
			));
		}

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.AuthenticationProviders
			.Insert(
				ProviderID.clone(),
				json!({
					"handle": ProviderHandle,

					"id": ProviderID,

					"label": Label,

					"options": Options.unwrap_or(Value::Null),

					"providerId": ProviderID,

					"registeredAt": NowMillis(),

					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Removes the provider and every stored session of `ProviderID`.
	async fn UnregisterAuthenticationProvider(
		&self,

		ProviderID:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		State.AuthenticationProviders.Remove(&ProviderID);

		let Prefix = format!("{}/", ProviderID);

		let mut Removed = Vec::new();

		for Key in State.AuthenticationSessions.Keys() {
			if !Key.starts_with(&Prefix) {
				continue;
			}

			if let Some(Stored) = State.AuthenticationSessions.Remove(&Key) {
				Removed.push(Stored);
			}
		}

		if !Removed.is_empty() {
			NotifySessionsChanged(&ProviderID, Vec::new(), Removed).await;
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
			self,

			&ProviderID,
		)
		.await;

		Ok(())
	}

	/// Creates a session through the extension host and stores it.
	async fn CreateSession(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,

		Options:Option<Value>,
	) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if IsInternalProvider(&ProviderID) {
			let Session = InternalSession(&ProviderID, &Scopes);

			return StoreInternalSession(self, &ProviderID, &Session).await;
		}

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Err(Invalid(
				"ProviderID",
				format!("Unknown authentication provider '{}'", ProviderID),
			));
		}

		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"createSession",
			json!([ProviderID, Scopes, OptionsValue]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.CreateSession failed: {}",
					Error
				),
			}
		})?;

		if Answer.is_null() {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Authentication::CreateSession for provider '{}' (the \
					 extension host returned no session)",
					ProviderID
				),
			});
		}

		let Session = serde_json::from_value::<
			Authentication::DTO::AuthenticationSession,
		>(Answer.clone())
		.map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!(
					"Created authentication session: {}",
					Error
				),
			}
		})?;

		let Serialized = serde_json::to_value(&Session).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!("AuthenticationSession: {}", Error),
			}
		})?;

		State
			.AuthenticationSessions
			.Insert(SessionKey(&ProviderID, &Session.ID), Serialized);

		NotifySessionsChanged(&ProviderID, vec![Answer.clone()], Vec::new())
			.await;

		crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
			self,

			&ProviderID,
		)
		.await;

		Ok(Answer)
	}

	/// Removes the stored session `ProviderID/SessionID`.
	async fn RemoveSession(
		&self,

		ProviderID:String,

		SessionID:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !IsInternalProvider(&ProviderID)
			&& State.AuthenticationProviders.Contains(&ProviderID)
		{
			let Some(RunTime) = RuntimeOf(self) else {
				return Err(Error_Common::Enum::IPCError {
					Description:
						"ApplicationRunTime is not managed; cannot reach \
						the extension host authentication provider"
							.to_string(),
				});
			};

			ProxyCocoon(
				&RunTime,
				Target::Enum::ExtHostAuthentication,
				"removeSession",
				json!([ProviderID, SessionID]),
				5000,
			)
			.await
			.map_err(|Error| {
				Error_Common::Enum::IPCError {
					Description:format!(
						"Authentication.RemoveSession failed: {}",
						Error
					),
				}
			})?;
		}

		if let Some(Removed) = State
			.AuthenticationSessions
			.Remove(&SessionKey(&ProviderID, &SessionID))
		{
			NotifySessionsChanged(&ProviderID, Vec::new(), vec![Removed]).await;
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
			self,

			&ProviderID,
		)
		.await;

		Ok(())
	}

	/// Validates `Token` against the stored sessions of `ProviderID`.
	async fn ValidateToken(
		&self,

		ProviderID:String,

		Token:String,
	) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Sessions = SessionsFor(State, &ProviderID)?;

		for Session in Sessions {
			if Session.AccessToken == Token {
				return Ok(json!({
					"providerId": ProviderID,

					"sessionId": Session.ID,

					"valid": true,
				}));
			}
		}

		Ok(json!({ "providerId": ProviderID, "valid": false }))
	}

	/// Returns every stored session of `ProviderID` matching `Scopes`.
	async fn GetSessions(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,

		Options:Option<Value>,
	) -> Result<
		Vec<Authentication::DTO::AuthenticationSession>,
		Error_Common::Enum,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Stored:Vec<Authentication::DTO::AuthenticationSession> =
			SessionsFor(State, &ProviderID)?
				.into_iter()
				.filter(|Session| ScopesMatch(Session, &Scopes))
				.collect();

		if !Stored.is_empty()
			|| IsInternalProvider(&ProviderID)
			|| !State.AuthenticationProviders.Contains(&ProviderID)
		{
			return Ok(Stored);
		}

		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"getSessions",
			json!([ProviderID, Scopes, OptionsValue]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.GetSessions failed: {}",
					Error
				),
			}
		})?;

		let mut Sessions = Vec::new();

		if let Some(Items) = Answer.as_array() {
			for Raw in Items {
				if let Ok(Session) = serde_json::from_value::<
					Authentication::DTO::AuthenticationSession,
				>(Raw.clone())
				{
					if let Ok(Serialized) = serde_json::to_value(&Session) {
						State.AuthenticationSessions.Insert(
							SessionKey(&ProviderID, &Session.ID),
							Serialized,
						);
					}

					Sessions.push(Session);
				}
			}
		}

		if !Sessions.is_empty() {
			crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
				self,

				&ProviderID,
			)
			.await;
		}

		Ok(Sessions)
	}

	/// Subscribes to authentication session changes.
	async fn OnDidChangeSessions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"authentication.onDidChangeSessions",
			ListenerHandle,
		);

		Ok(())
	}

	/// Returns every session matching `Constraint` through the ext host's
	/// `$getSessionsFromChallenges` route and records the returned sessions.
	async fn GetSessionsFromChallenges(
		&self,

		ProviderID:String,

		Constraint:Value,

		Options:Option<Value>,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Err(Invalid(
				"ProviderID",
				format!("Unknown authentication provider '{}'", ProviderID),
			));
		}

		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"getSessionsFromChallenges",
			json!([ProviderID, Constraint, OptionsValue]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.GetSessionsFromChallenges failed: {}",
					Error
				),
			}
		})?;

		let mut Sessions = Vec::new();

		if let Some(Items) = Answer.as_array() {
			for Raw in Items {
				if let Ok(Session) = serde_json::from_value::<
					Authentication::DTO::AuthenticationSession,
				>(Raw.clone())
				{
					if let Ok(Serialized) = serde_json::to_value(&Session) {
						State.AuthenticationSessions.Insert(
							SessionKey(&ProviderID, &Session.ID),
							Serialized,
						);
					}

					Sessions.push(Raw.clone());
				}
			}
		}

		if !Sessions.is_empty() {
			crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
				self,

				&ProviderID,
			)
			.await;
		}

		Ok(Sessions)
	}

	/// Creates a session from `Constraint` through the ext host's
	/// `$createSessionFromChallenges` route and records it.
	async fn CreateSessionFromChallenges(
		&self,

		ProviderID:String,

		Constraint:Value,

		Options:Option<Value>,
	) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Err(Invalid(
				"ProviderID",
				format!("Unknown authentication provider '{}'", ProviderID),
			));
		}

		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"createSessionFromChallenges",
			json!([ProviderID, Constraint, OptionsValue]),
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.CreateSessionFromChallenges failed: {}",
					Error
				),
			}
		})?;

		if Answer.is_null() {
			return Err(Error_Common::Enum::FeatureNotAvailable {
				FeatureName:format!(
					"Authentication::CreateSessionFromChallenges for provider \
					 '{}' (the extension host returned no session)",
					ProviderID
				),
			});
		}

		let Session = serde_json::from_value::<
			Authentication::DTO::AuthenticationSession,
		>(Answer.clone())
		.map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!(
					"Created authentication session from challenges: {}",
					Error
				),
			}
		})?;

		let Serialized = serde_json::to_value(&Session).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!("AuthenticationSession: {}", Error),
			}
		})?;

		State
			.AuthenticationSessions
			.Insert(SessionKey(&ProviderID, &Session.ID), Serialized);

		NotifySessionsChanged(&ProviderID, vec![Answer.clone()], Vec::new())
			.await;

		crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::NotifyAuthenticationAccessChanged(
			self,

			&ProviderID,
		)
		.await;

		Ok(Answer)
	}

	/// Registers a dynamic authentication provider through the ext host's
	/// `$registerDynamicAuthProvider` route and records the provider handle.
	async fn RegisterDynamicAuthProvider(
		&self,

		ProviderID:String,

		Details:Value,
	) -> Result<(), Error_Common::Enum> {
		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		// The reverse route reads `providerId` at position 6 or by name; make
		// sure the trait's explicit `ProviderID` is present even when the
		// caller's `Details` omitted it.
		let Payload = match Details {
			Value::Object(mut Object) => {
				Object
					.entry("providerId".to_string())
					.or_insert_with(|| json!(ProviderID));

				Value::Object(Object)
			},

			Value::Array(mut Items) => {
				while Items.len() < 7 {
					Items.push(Value::Null);
				}

				if Items[6].is_null() {
					Items[6] = json!(ProviderID);
				}

				Value::Array(Items)
			},

			Other => Other,
		};

		ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"registerDynamicAuthProvider",
			Payload,
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.RegisterDynamicAuthProvider failed: {}",
					Error
				),
			}
		})?;

		if !ProviderID.is_empty() {
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.AuthenticationProviders
				.Insert(
					ProviderID.clone(),
					json!({
						"dynamic": true,
						"handle": 0,
						"id": ProviderID,
						"label": "",
						"options": Value::Null,
						"providerId": ProviderID,
						"registeredAt": NowMillis(),
						"sidecar": "cocoon-main",
					}),
				);
		}

		Ok(())
	}

	/// Registers an XAA authentication provider through the ext host's
	/// `$registerXaaAuthProvider` route.
	async fn RegisterXaaAuthProvider(
		&self,

		Details:Value,
	) -> Result<(), Error_Common::Enum> {
		let Some(RunTime) = RuntimeOf(self) else {
			return Err(Error_Common::Enum::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		ProxyCocoon(
			&RunTime,
			Target::Enum::ExtHostAuthentication,
			"registerXaaAuthProvider",
			Details,
			5000,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.RegisterXaaAuthProvider failed: {}",
					Error
				),
			}
		})?;

		Ok(())
	}

	/// Sends updated dynamic-provider tokens to the ext host notification
	/// route `$onDidChangeDynamicAuthProviderTokens`.
	async fn OnDidChangeDynamicAuthProviderTokens(
		&self,

		ProviderID:String,

		ClientID:Option<String>,

		Tokens:Value,
	) -> Result<(), Error_Common::Enum> {
		crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens"
				.to_string(),
			json!([ProviderID, ClientID, Tokens]),
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Authentication.OnDidChangeDynamicAuthProviderTokens failed: \
				 {}",
					Error
				),
			}
		})?;

		Ok(())
	}
}
