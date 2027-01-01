//! # LibraryMountain::Environment::Language::AuthenticationProvider: `Authentication::ContractAuthentication` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Authentication::ContractAuthentication` for `MountainEnvironment` on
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
//!   same session instead of rejecting the unknown provider. `GetSessions`
//!   returns the stored internal session when present; when none is stored it
//!   synthesizes and stores one for non-empty requested scopes, while an empty
//!   scope list returns an empty list (the account-menu probe upstream does not
//!   create a session).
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
//!   `MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn`
//!   so the chat model access list reacts to `__<extension>/...` session changes.
//! - `OnDidChangeSessions` records its `ListenerHandle` through
//!   `SubscriptionProvider` under `authentication.onDidChangeSessions`.
//! - Refuses an empty provider id with `InvalidArgument`; a proxy or missing
//!   runtime failure is `IPCError` (mechanism: `Result`).
//! - Under `ReactorProviders`, every `ExtHostAuthentication$*` request/response
//!   call is admitted by `ReactorProviders::Proactor::Runtime::Invoke_Protocol`
//!   as the derived `ExtHostAuthentication` protocol with its exact method
//!   (`getSession`, `getAccounts`, `getSessions`, `createSession`,
//!   `removeSession`, `getSessionsFromChallenges`,
//!   `createSessionFromChallenges`, `registerDynamicAuthProvider`,
//!   `registerXaaAuthProvider`). The invoker is the existing cancellable
//!   `ForwardCancellable` path (5 s timeout, cancel on drop, request-id
//!   registration); the caller's `Authentication.<Method> failed: <text>`
//!   `IPCError` mapping is unchanged. With the feature off the original
//!   `ProxyCocoon` requests are kept unchanged.
//! - The authentication notifications are not protocol invocations and never
//!   enter the request proactor. `OnDidChangeDynamicAuthProviderTokens`
//!   (`ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens`) is a
//!   state-changing token push with a caller-visible `Result`; it stays on the
//!   direct `SendNotification` route and maps a transport failure to an
//!   explicit `IPCError` (it is not queued through `ReactorBestEffort`, which
//!   would hide the refusal). The session-change notification
//!   (`$onDidChangeAuthenticationSessions` via `NotifySessionsChanged`) is
//!   fire-and-forget: with `ReactorProviders` and `ReactorBestEffort` compiled
//!   it is submitted verbatim to the bounded best-effort notification proactor
//!   and a non-accepted outcome is logged; otherwise the direct
//!   `SendNotification` route logs and swallows failures. The transport
//!   manifest marks the `ExtHostAuthentication$*` notification routes as
//!   `Notification`; no request/reply invocation is fabricated for them.
//!   `$onDidUnregisterAuthenticationProvider` is a manifest notification with
//!   no Mountain sender, so none is invented here.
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

#[async_trait]
impl Authentication::ContractAuthentication for MountainEnvironment {

	/// Returns the first stored session matching `Scopes`, or asks the
	/// extension host when the provider is registered.
	async fn GetSession(
		&self,

		ProviderID:String,

		Scopes:Vec<String>,

		Options:Option<Value>,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Sessions = SessionsFor::Fn(State, &ProviderID)?;

		if IsInternalProvider::Fn(&ProviderID) {
			if let Some(Session) = Sessions.into_iter().next() {
				return Ok(Some(SerializeSession::Fn(&Session)?));
			}

			let Session = InternalSession::Fn(&ProviderID, &Scopes);

			return Ok(Some(
				StoreInternalSession::Fn(self, &ProviderID, &Session).await?,
			));
		}

		if let Some(Session) = Sessions
			.into_iter()
			.find(|Session| ScopesMatch::Fn(Session, &Scopes))

		{
			return Ok(Some(SerializeSession::Fn(&Session)?));
		}

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Ok(None);
		}

		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyAuthentication(
			self,

			&RunTime,

			"getSession",

			json!([ProviderID, Scopes, OptionsValue]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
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
			Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

		>(Answer.clone())

		{
			if let Ok(Serialized) = serde_json::to_value(&Session) {
				crate::MainThreadWrite!(
					State.AuthenticationSessions,

					Insert(
						SessionKey::Fn(&ProviderID, &Session.ID),

						Serialized,
					)
				);
			}
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Sessions = SessionsFor::Fn(State, &ProviderID)?;

		if !Sessions.is_empty() {
			let mut Accounts = Vec::new();

			let mut Seen = BBTreeSet::new();

			for Session in Sessions {
				if Seen.insert(Session.Account.ID.clone()) {
					Accounts.push(
						serde_json::to_value(&Session.Account).map_err(
							|Error| {
								Error_Common::ErrorCommon::SerializationError {
									Description:format!(
										"AuthenticationAccount: {}",

										Error
									),
								}
							},
						)?,
					);
				}
			}

			return Ok(Accounts);
		}

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Ok(Vec::new());
		}

		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let Answer = ProxyAuthentication(
			self,

			&RunTime,

			"getAccounts",

			json!([ProviderID]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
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
	) -> Result<(), Error_Common::ErrorCommon> {
		if ProviderID.is_empty() {
			return Err(Invalid::Fn(
				"ProviderID",

				"An authentication provider requires a non-empty id"
					.to_string(),
			));
		}

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.AuthenticationProviders,

			Insert(
				ProviderID.clone(),

				json!({
					"handle": ProviderHandle,

					"id": ProviderID,

					"label": Label,

					"options": Options.unwrap_or(Value::Null),

					"providerId": ProviderID,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Removes the provider and every stored session of `ProviderID`.
	async fn UnregisterAuthenticationProvider(
		&self,

		ProviderID:String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		crate::MainThreadWrite!(
			State.AuthenticationProviders,

			Remove(&ProviderID)
		);

		let Prefix = format!("{}/", ProviderID);

		let mut Removed = Vec::new();

		for Key in State.AuthenticationSessions.Keys() {
			if !Key.starts_with(&Prefix) {
				continue;
			}

			if let Some(Stored) = crate::MainThreadWrite!(
				State.AuthenticationSessions,

				Remove(&Key)
			) {
				Removed.push(Stored);
			}
		}

		if !Removed.is_empty() {
			NotifySessionsChanged::Fn(&ProviderID, Vec::new(), Removed).await;
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<Value, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if IsInternalProvider::Fn(&ProviderID) {
			let Session = InternalSession::Fn(&ProviderID, &Scopes);

			return StoreInternalSession::Fn(self, &ProviderID, &Session).await;
		}

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Err(Invalid::Fn(
				"ProviderID",

				format!("Unknown authentication provider '{}'", ProviderID),
			));
		}

		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyAuthentication(
			self,

			&RunTime,

			"createSession",

			json!([ProviderID, Scopes, OptionsValue]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description:format!(
					"Authentication.CreateSession failed: {}",

					Error
				),
			}
		})?;

		if Answer.is_null() {
			return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName:format!(
					"Authentication::CreateSession for provider '{}' (the \
					 extension host returned no session)",
					ProviderID
				),
			});
		}

		let Session = serde_json::from_value::<
			Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

		>(Answer.clone())
		.map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:format!(
					"Created authentication session: {}",

					Error
				),
			}
		})?;

		let Serialized = serde_json::to_value(&Session).map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:format!("AuthenticationSession: {}", Error),
			}
		})?;

		crate::MainThreadWrite!(
			State.AuthenticationSessions,

			Insert(SessionKey::Fn(&ProviderID, &Session.ID), Serialized)
		);

		NotifySessionsChanged::Fn(
			&ProviderID,

			vec![Answer.clone()],

			Vec::new(),
		)
		.await;

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !IsInternalProvider::Fn(&ProviderID)

			&& State.AuthenticationProviders.Contains(&ProviderID)

		{
			let Some(RunTime) = RuntimeOf::Fn(self) else {
				return Err(Error_Common::ErrorCommon::IPCError {
					Description:
						"ApplicationRunTime is not managed; cannot reach \
						the extension host authentication provider"
							.to_string(),
				});
			};

			ProxyAuthentication(
				self,

				&RunTime,

				"removeSession",

				json!([ProviderID, SessionID]),
			)
			.await
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description:format!(
						"Authentication.RemoveSession failed: {}",

						Error
					),
				}
			})?;
		}

		if let Some(Removed) = crate::MainThreadWrite!(
			State.AuthenticationSessions,

			Remove(&SessionKey::Fn(&ProviderID, &SessionID))
		) {
			NotifySessionsChanged::Fn(&ProviderID, Vec::new(), vec![Removed])
				.await;
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<Value, Error_Common::ErrorCommon> {
		let Sessions = SessionsFor::Fn(
			&self.ApplicationState.Feature.MainThread.Services,

			&ProviderID,
		)?;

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
		Vec<Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession>,

		Error_Common::ErrorCommon,

	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if IsInternalProvider::Fn(&ProviderID) {
			if let Some(Session) =
				SessionsFor::Fn(State, &ProviderID)?.into_iter().next()

			{
				return Ok(vec![Session]);
			}

			if Scopes.is_empty() {
				return Ok(Vec::new());
			}

			let Session = InternalSession::Fn(&ProviderID, &Scopes);

			StoreInternalSession::Fn(self, &ProviderID, &Session).await?;

			return Ok(vec![Session]);
		}

		let Stored:Vec<
			Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

		> = SessionsFor::Fn(State, &ProviderID)?
			.into_iter()
			.filter(|Session| ScopesMatch::Fn(Session, &Scopes))
			.collect();

		if !Stored.is_empty()

			|| !State.AuthenticationProviders.Contains(&ProviderID)

		{
			return Ok(Stored);
		}

		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyAuthentication(
			self,

			&RunTime,

			"getSessions",

			json!([ProviderID, Scopes, OptionsValue]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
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
					Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

				>(Raw.clone())

				{
					if let Ok(Serialized) = serde_json::to_value(&Session) {
						crate::MainThreadWrite!(
							State.AuthenticationSessions,

							Insert(
								SessionKey::Fn(&ProviderID, &Session.ID),

								Serialized,
							)
						);
					}

					Sessions.push(Session);
				}
			}
		}

		if !Sessions.is_empty() {
			crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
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
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Err(Invalid::Fn(
				"ProviderID",

				format!("Unknown authentication provider '{}'", ProviderID),
			));
		}

		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyAuthentication(
			self,

			&RunTime,

			"getSessionsFromChallenges",

			json!([ProviderID, Constraint, OptionsValue]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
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
					Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

				>(Raw.clone())

				{
					if let Ok(Serialized) = serde_json::to_value(&Session) {
						crate::MainThreadWrite!(
							State.AuthenticationSessions,

							Insert(
								SessionKey::Fn(&ProviderID, &Session.ID),

								Serialized,
							)
						);
					}

					Sessions.push(Raw.clone());
				}
			}
		}

		if !Sessions.is_empty() {
			crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<Value, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !State.AuthenticationProviders.Contains(&ProviderID) {
			return Err(Invalid::Fn(
				"ProviderID",

				format!("Unknown authentication provider '{}'", ProviderID),
			));
		}

		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		let OptionsValue = Options
			.filter(|Value| Value.is_object())
			.unwrap_or_else(|| json!({}));

		let Answer = ProxyAuthentication(
			self,

			&RunTime,

			"createSessionFromChallenges",

			json!([ProviderID, Constraint, OptionsValue]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description:format!(
					"Authentication.CreateSessionFromChallenges failed: {}",

					Error
				),
			}
		})?;

		if Answer.is_null() {
			return Err(Error_Common::ErrorCommon::FeatureNotAvailable {
				FeatureName:format!(
					"Authentication::CreateSessionFromChallenges for provider \
					 '{}' (the extension host returned no session)",
					ProviderID
				),
			});
		}

		let Session = serde_json::from_value::<
			Authentication::DTO::Session::AuthenticationSession::SessionAuthenticationSession,

		>(Answer.clone())
		.map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:format!(
					"Created authentication session from challenges: {}",

					Error
				),
			}
		})?;

		let Serialized = serde_json::to_value(&Session).map_err(|Error| {
			Error_Common::ErrorCommon::SerializationError {
				Description:format!("AuthenticationSession: {}", Error),
			}
		})?;

		crate::MainThreadWrite!(
			State.AuthenticationSessions,

			Insert(SessionKey::Fn(&ProviderID, &Session.ID), Serialized)
		);

		NotifySessionsChanged::Fn(
			&ProviderID,

			vec![Answer.clone()],

			Vec::new(),
		)
		.await;

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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
	) -> Result<(), Error_Common::ErrorCommon> {
		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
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

		ProxyAuthentication(
			self,

			&RunTime,

			"registerDynamicAuthProvider",

			Payload,
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description:format!(
					"Authentication.RegisterDynamicAuthProvider failed: {}",

					Error
				),
			}
		})?;

		if !ProviderID.is_empty() {
			crate::MainThreadWrite!(
				self.ApplicationState
					.Feature
					.MainThread
					.Services
					.AuthenticationProviders,

				Insert(
					ProviderID.clone(),

					json!({
						"dynamic": true,
						"handle": 0,
						"id": ProviderID,
						"label": "",
						"options": Value::Null,
						"providerId": ProviderID,
						"registeredAt": NowMillis::Fn(),
						"sidecar": "cocoon-main",
					}),
				)
			);
		}

		Ok(())
	}

	/// Registers an XAA authentication provider through the ext host's
	/// `$registerXaaAuthProvider` route.
	async fn RegisterXaaAuthProvider(
		&self,

		Details:Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let Some(RunTime) = RuntimeOf::Fn(self) else {
			return Err(Error_Common::ErrorCommon::IPCError {
				Description:"ApplicationRunTime is not managed; cannot reach \
					the extension host authentication provider"
					.to_string(),
			});
		};

		ProxyAuthentication(self, &RunTime, "registerXaaAuthProvider", Details)
			.await
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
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
	///
	/// `ReactorProviders` classification: the manifest lists
	/// `Reverse/ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens/
	/// Notification`, so this is a fire-and-forget notification, not a
	/// request/reply provider invocation. It stays on the direct
	/// `SendNotification` path and reports an explicit `IPCError` when the
	/// transport fails; no proactor request is fabricated for it.
	async fn OnDidChangeDynamicAuthProviderTokens(
		&self,

		ProviderID:String,

		ClientID:Option<String>,

		Tokens:Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostAuthentication$onDidChangeDynamicAuthProviderTokens"
				.to_string(),

			json!([ProviderID, ClientID, Tokens]),
		)
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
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

/// Sends one `ExtHostAuthentication$<Method>` request to `cocoon-main`.
///
/// Under `ReactorProviders` the request is admitted by the shared protocol
/// proactor; with the feature off it is the original 5 s `ProxyCocoon`
/// request.
async fn ProxyAuthentication(
	Environment:&MountainEnvironment,

	RunTime:&Arc<ApplicationRunTime>,

	Method:&str,

	Arguments:Value,
) -> Result<Value, String> {

	#[cfg(feature = "ReactorProviders")]
	{
		let _ = RunTime;

		crate::Environment::Language::ReactorProviders::Protocols::Authentication_Request(
			Environment,

			Method,

			Arguments,
		)
		.await
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		ProxyCocoon(
			RunTime,

			Target::Enum::ExtHostAuthentication,

			Method,

			Arguments,

			5000,
		)
		.await
	}
}

/// NowMillis.
pub mod NowMillis;

/// Invalid.
pub mod Invalid;

/// SessionKey.
pub mod SessionKey;

/// RuntimeOf.
pub mod RuntimeOf;

/// ScopesMatch.
pub mod ScopesMatch;

/// SessionsFor.
pub mod SessionsFor;

/// IsInternalProvider.
pub mod IsInternalProvider;

/// InternalSession.
pub mod InternalSession;

/// SerializeSession.
pub mod SerializeSession;

/// StoreInternalSession.
pub mod StoreInternalSession;

/// NotifySessionsChanged.
pub mod NotifySessionsChanged;

use std::sync::Arc;

use Common::{Authentication, Error::Common as Error_Common, IPC::DTO::Target};

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
};

use bbtree::unsync::BBTreeSet;
