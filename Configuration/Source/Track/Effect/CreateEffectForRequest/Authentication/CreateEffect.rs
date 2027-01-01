//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Authentication::CreateEffect: authentication effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for each authentication method and the MainThread
//!   dynamic-provider methods; the parent router (`super`) documents the method
//!   list and behavior.
//! - Refuses a method outside the list with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - See the parent router's Limits section.

pub fn Fn<R:Runtime>(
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

					Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Authentication",
						),
					)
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
				let provider_id =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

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
							if !super::IsSessionDTO::Fn(Session) {
								continue;
							}

							if let Some(SessionID) = Session
								.get("id")
								.and_then(Value::as_str)
								.filter(|Text| !Text.is_empty())

							{
								crate::MainThreadWrite!(
									State.AuthenticationSessions,

									Insert(
										SessionKey(&provider_id, SessionID),

										Session.clone(),
									)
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
								crate::MainThreadWrite!(
									State.AuthenticationSessions,

									Remove(&SessionKey(
										&provider_id,

										SessionID
									),)
								);
							}
						}
					}
				}

				crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
					&run_time.Environment,

					&provider_id,
				)
				.await;

				let Payload = json!({
					"providerId": provider_id,
					"added": added,
					"removed": removed,
				});

				match Vine::Client::Dispatch::SendNotification::Fn(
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

						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Authentication",
							),
						)
					},

					Err(error) => {
						dev_log!(
							"ipc",

							"warn: [Authentication.OnSessionsChange] Cocoon \
							 notification failed ({:?})",
							error
						);

						// Non-fatal: return null so the caller is not blocked.
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Authentication",
							),
						)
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
				let ProviderID =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

				if ProviderID.is_empty() {
					return Err("getSession: missing provider id".to_string());
				}

				let Session = run_time
					.Environment
					.GetSession(
						ProviderID,

						super::Parameters::ScopesOf::Fn(&Parameters),

						super::Parameters::SessionOptionsOf::Fn(&Parameters),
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
				let ProviderID =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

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
					.unwrap_or_else(|| {
						super::Parameters::ProviderIDOf::Fn(&Parameters)
					});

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

				#[cfg(not(feature = "ReactorRegistry"))]
				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle();

				#[cfg(feature = "ReactorRegistry")]
				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle()
					.await;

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

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		// MainThreadAuthenticationShape.$unregisterAuthenticationProvider.
		"unregisterAuthenticationProvider" => {
			effect!(run_time, {
				let ProviderID =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

				run_time
					.Environment
					.UnregisterAuthenticationProvider(ProviderID)
					.await
					.map_err(|Error| Error.to_string())?;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		// MainThreadAuthenticationShape.$ensureProvider: Mountain has no
		// provider-activation callback, so report whether the provider is
		// already registered without inventing a registration.
		"ensureProvider" => {
			effect!(run_time, {
				let ProviderID =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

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

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		// MainThreadAuthenticationShape.$removeSession.
		"removeSession" => {
			effect!(run_time, {
				let ProviderID =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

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

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		// MainThreadAuthenticationShape dynamic-provider and interactive
		// methods.
		"getSessionsForDynamicAuthProvider" => {
			effect!(run_time, {
				let (ProviderID, ClientID) =
					super::Parameters::DynamicProviderArgs::Fn(&Parameters);

				if ProviderID.is_empty() || ClientID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Authentication",
						),
					);
				}

				let Key = super::Secrets::DynamicSessionsKey::Fn(
					&ProviderID,

					&ClientID,
				);

				match super::Secrets::ReadSecret::Fn(
					&run_time.Environment,

					&Key,
				)
				.await
				{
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

								Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Effect:Authentication"))
							},
						}
					},

					None => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Authentication",
							),
						)
					},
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

				let Consent = crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Authentication",
						),
					);
				}

				let ClientIDReply = crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Authentication",
						),
					);
				}

				let ClientSecretReply = crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Authentication",
						),
					);
				}

				let Reply = crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Authentication",
						),
					);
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
							super::Secrets::AuthSecretNamespace::Const
								.to_string(),

							Key.clone(),
						)
						.await
				} else {
					run_time
						.Environment
						.StoreSecret(
							super::Secrets::AuthSecretNamespace::Const
								.to_string(),

							Key.clone(),

							Secret.clone(),
						)
						.await
				};

				M!(Stored |> Best_Effort(|Error| dev_log!(
					"ipc",

					"warn: [promptForResourceClientSecret] secret store \
					 failed for '{}': {}",
					Key,

					Error
				)));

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

				#[cfg(not(feature = "ReactorRegistry"))]
				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle();

				#[cfg(feature = "ReactorRegistry")]
				let Handle = run_time
					.Environment
					.ApplicationState
					.GetNextProviderHandle()
					.await;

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

				let Key =
					super::Secrets::ClientRegistrationKey::Fn(&ProviderID);

				let Registration = json!({
					"authorizationServer": AuthorizationServer,
					"clientId": ClientID.clone().unwrap_or_default(),
					"clientSecret": ClientSecret,
					"label": Label,
				});

				let Serialized = serde_json::to_string(&Registration)
					.map_err(|Error| Error.to_string())?;

				super::Secrets::WriteSecret::Fn(
					&run_time.Environment,

					&Key,

					&Serialized,
				)
				.await?;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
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
					.unwrap_or_else(|| {
						super::Parameters::ProviderIDOf::Fn(&Parameters)
					});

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

				let Key =
					super::Secrets::ClientRegistrationKey::Fn(&ProviderID);

				let Existing = match super::Secrets::ReadSecret::Fn(
					&run_time.Environment,

					&Key,
				)
				.await
				{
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

				super::Secrets::WriteSecret::Fn(
					&run_time.Environment,

					&Key,

					&Serialized,
				)
				.await?;

				crate::MainThreadWrite!(
					State.AuthenticationProviders,

					UpdateEntry(&ProviderID, move |Entry| {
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
					},)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		// MainThreadAuthenticationShape.$setSessionsForDynamicAuthProvider:
		// persist the token array and mirror the token-change notification to
		// Cocoon (`$onDidChangeDynamicAuthProviderTokens`).
		"setSessionsForDynamicAuthProvider" => {
			effect!(run_time, {
				let (ProviderID, ClientID) =
					super::Parameters::DynamicProviderArgs::Fn(&Parameters);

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

				let Key = super::Secrets::DynamicSessionsKey::Fn(
					&ProviderID,

					&ClientID,
				);

				let Serialized =
					serde_json::to_string(&Value::Array(Items.clone()))
						.map_err(|Error| Error.to_string())?;

				super::Secrets::WriteSecret::Fn(
					&run_time.Environment,

					&Key,

					&Serialized,
				)
				.await?;

				M!(Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"$onDidChangeDynamicAuthProviderTokens".to_string(),

					json!({
						"authProviderId": ProviderID,
						"clientId": ClientID,
						"tokens": Items,
					}),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"ipc",

					"warn: [setSessionsForDynamicAuthProvider] Cocoon \
					 token-change notification failed ({:?})",
					Error
				)));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		// MainThreadAuthenticationShape.$sendDidChangeSessions(providerId,
		// event): mirror the change event to Cocoon on the same notification
		// channel `Authentication.OnSessionsChange` uses.
		"sendDidChangeSessions" => {
			effect!(run_time, {
				let ProviderID =
					super::Parameters::ProviderIDOf::Fn(&Parameters);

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
								if !super::IsSessionDTO::Fn(Session) {
									continue;
								}

								if let Some(SessionID) = Session
									.get("id")
									.and_then(Value::as_str)
									.filter(|Text| !Text.is_empty())

								{
									crate::MainThreadWrite!(
										State.AuthenticationSessions,

										Insert(
											SessionKey(&ProviderID, SessionID),

											Session.clone(),
										)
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
								crate::MainThreadWrite!(
									State.AuthenticationSessions,

									Remove(&SessionKey(&ProviderID, SessionID),)
								);
							}
						}
					}
				}

				crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn(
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

				match Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"$onDidChangeAuthenticationSessions".to_string(),

					Payload,
				)
				.await
				{
					Ok(()) => {
						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Authentication",
							),
						)
					},

					Err(error) => {
						dev_log!(
							"ipc",

							"warn: [sendDidChangeSessions] Cocoon \
							 notification failed ({:?})",
							error
						);

						Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::DiscardReasonRow::New(
								"Effect:Authentication",
							),
						)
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

				let Reply = crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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

				let Reply = crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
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

				let Copied = match Hosted::Execution::Spawn::Blocking(Hosted::Execution::Lane::ExecutionLane::Background,

					move || -> Result<(), String> {
						crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Write_Text(&Code)
					},
				)
				.await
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
		// the parent router's Limits section.
		"waitForUriHandler" => {
			effect!(_run_time, {
				dev_log!(
					"ipc",

					"warn: [waitForUriHandler] unsupported: Mountain has no \
					 URI-callback dispatch channel; returning null"
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Authentication",
					),
				)
			})
		},

		_ => None,
	}
}

use Common::{
	Authentication::ContractAuthentication as _,
	IPC::{DTO::Target, SkyEvent},
	Secret,
	Secret::Provider::SecretProviderTrait as _,
};

use serde_json::{Value, json};

use tauri::{Emitter, Runtime};

use crate::{
	Environment::AuthenticationProvider::SessionKey::Fn as SessionKey,
	Track::Effect::{
		CreateEffectForRequest::Utilities::{
			Params::Text::StringAt::Fn as StringAt,
			Proxy::ProxyCocoon,
		},
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
